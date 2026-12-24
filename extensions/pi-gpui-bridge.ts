/**
 * Pi GPUI bridge.
 *
 * Pi GPUI loads this file with `pi --mode rpc --extension <path>` for its
 * own pi processes only; nothing is installed. It fills three gaps in pi's RPC
 * protocol:
 *
 * 1. Moving within the session tree: the app sends
 *    `/pi-gpui-navigate <entryId> [summarize]` as a prompt and reloads the
 *    transcript when pi answers "handled".
 * 2. Usage details for the context popover and bottom status bar: the last
 *    turn's tokens, the prompt cache lifetime, whether the provider is local
 *    or bills a subscription, and live plan-limit percentages from both
 *    provider response headers and provider usage endpoints (Kimi Code,
 *    Anthropic OAuth, ChatGPT/Codex, GitHub Copilot, Z.ai, MiniMax,
 *    OpenRouter, and generic rate-limit headers). They are published as JSON
 *    through `setStatus("pi-gpui:usage", ...)`, which RPC forwards.
 * 3. Execution guardrail mode (`auto` / `ask` / `plan`): the app sends
 *    `/pi-gpui-mode <mode>` as an internal command; `ask` asks for confirmation
 *    via `ctx.ui.confirm` before mutating tools (`edit`, `write`, `bash`,
 *    `powershell`, custom tools) and `plan` blocks mutating tools altogether.
 */
const STATUS_KEY = "pi-gpui:usage";
const READ_ONLY_TOOLS = new Set(["read", "grep", "find", "ls"]);
const USAGE_FETCH_TIMEOUT_MS = 8_000;
const USAGE_MIN_INTERVAL_MS = 8_000;
const USAGE_STALE_INTERVAL_MS = 60_000;
const USAGE_ERROR_BACKOFF_MS = 30_000;
const USAGE_POLL_INTERVAL_MS = 120_000;

type PlanLimit = {
	windowMinutes: number;
	usedPercent: number;
	resetsAt?: number;
	label?: string;
};
type LimitSource = "headers" | "api" | "fallback";
type CachedLimits = { limits: PlanLimit[]; updatedAt: number; source: LimitSource };
type ExecutionMode = "auto" | "ask" | "plan";

export default function (pi: any) {
	const limitsByProvider = new Map<string, CachedLimits>();
	const inFlight = new Map<string, Promise<void>>();
	const nextAllowedFetchAt = new Map<string, number>();
	let executionMode: ExecutionMode = "auto";
	let latestCtx: any = null;

	pi.registerCommand("pi-gpui-mode", {
		description: "Internal: used by Pi GPUI to set Auto / Ask / Plan execution mode",
		handler: async (args: string) => {
			const next = args.trim().toLowerCase();
			if (next === "auto" || next === "ask" || next === "plan") {
				executionMode = next;
			}
		},
	});

	pi.on("tool_call", async (event: any, ctx: any) => {
		if (executionMode === "auto") return undefined;
		const toolName = String(event?.toolName ?? "tool");
		if (READ_ONLY_TOOLS.has(toolName)) return undefined;

		if (executionMode === "plan") {
			return {
				block: true,
				reason:
					"Plan mode is active (read-only). Do not edit files or run shell commands; describe your proposed plan instead.",
			};
		}

		// Ask approval mode: confirm mutating tools via pi-gpui's inline dialog.
		const summary = summarizeToolCall(toolName, event?.input);
		if (!ctx?.hasUI || typeof ctx?.ui?.confirm !== "function") {
			return { block: true, reason: "Approval required in Ask mode, but UI is unavailable." };
		}
		const approved = await ctx.ui.confirm(`Allow ${toolName}?`, summary);
		if (!approved) {
			return { block: true, reason: `User denied ${toolName} in Ask mode.` };
		}
		return undefined;
	});

	pi.registerCommand("pi-gpui-navigate", {
		description: "Internal: used by Pi GPUI to move within the session tree",
		handler: async (args: string, ctx: any) => {
			const [targetId, mode] = args.trim().split(/\s+/);
			if (!targetId) return;
			await ctx.waitForIdle?.();
			await ctx.navigateTree(targetId, { summarize: mode === "summarize" });
		},
	});

	const publish = (ctx: any) => {
		try {
			latestCtx = ctx;
			const model = ctx.model;
			if (!model || !ctx.hasUI) return;
			const branch = ctx.sessionManager.getBranch();
			const last = latestAssistantUsage(branch);
			let touchedAt: number | undefined;
			if (last && last.provider === model.provider && last.model === model.id) {
				touchedAt = last.at;
				for (const entry of branch) {
					if (entry.type !== "usage" || entry.kind !== "cache_warm" || entry.provider !== model.provider) continue;
					const at = Date.parse(entry.timestamp);
					if (Number.isFinite(at) && at > touchedAt) touchedAt = at;
				}
			}
			const retention = process.env.PI_CACHE_RETENTION === "long" ? "long" : "short";
			const local = isLocalModel(model);
			const subscription = !local && isSubscriptionProvider(model, ctx);
			const cached = limitsByProvider.get(String(model.provider ?? ""));
			ctx.ui.setStatus(
				STATUS_KEY,
				JSON.stringify({
					subscription,
					local,
					lastTurn: last?.counts,
					cacheSeconds: model.promptCache?.[retention],
					cacheTouchedAt: touchedAt,
					limits: !local && cached && cached.limits.length > 0 ? cached.limits : undefined,
				}),
			);
		} catch {}
	};

	const refreshProviderLimits = (ctx: any, force = false) => {
		try {
			latestCtx = ctx;
			const model = ctx?.model;
			if (!model || !ctx?.hasUI || isLocalModel(model)) return;
			const provider = String(model.provider ?? "");
			if (!provider || !supportsRemoteUsage(model, ctx)) return;
			if (inFlight.has(provider)) return;

			const now = Date.now();
			const cached = limitsByProvider.get(provider);
			// Skip remote fetch when authoritative response headers already gave fresh limits.
			if (cached?.source === "headers" && now - cached.updatedAt < USAGE_STALE_INTERVAL_MS) {
				return;
			}
			const minGap = force ? USAGE_MIN_INTERVAL_MS : USAGE_STALE_INTERVAL_MS;
			const allowedAt = nextAllowedFetchAt.get(provider) ?? 0;
			if (now < allowedAt) return;
			if (!force && cached && now - cached.updatedAt < minGap) return;

			nextAllowedFetchAt.set(provider, now + USAGE_MIN_INTERVAL_MS);
			const task = (async () => {
				try {
					const fetched = await fetchProviderLimits(model, ctx);
					if (fetched && fetched.length > 0) {
						limitsByProvider.set(provider, {
							limits: fetched,
							updatedAt: Date.now(),
							source: "api",
						});
						if (latestCtx?.model?.provider === provider) {
							publish(latestCtx);
						}
					} else if (fetched === null) {
						nextAllowedFetchAt.set(provider, Date.now() + USAGE_ERROR_BACKOFF_MS);
					}
				} catch {
					nextAllowedFetchAt.set(provider, Date.now() + USAGE_ERROR_BACKOFF_MS);
				} finally {
					inFlight.delete(provider);
				}
			})();
			inFlight.set(provider, task);
		} catch {}
	};

	// Keep remote subscription usage fresh while idle without holding the process open.
	const pollTimer = setInterval(() => {
		if (latestCtx?.model) {
			refreshProviderLimits(latestCtx, false);
		}
	}, USAGE_POLL_INTERVAL_MS);
	(pollTimer as any)?.unref?.();

	pi.on("session_shutdown", () => {
		clearInterval(pollTimer);
		latestCtx = null;
	});
	pi.on("session_start", (_event: unknown, ctx: any) => {
		publish(ctx);
		refreshProviderLimits(ctx, true);
	});
	pi.on("model_select", (_event: unknown, ctx: any) => {
		publish(ctx);
		refreshProviderLimits(ctx, true);
	});
	pi.on("agent_settled", (_event: unknown, ctx: any) => {
		publish(ctx);
		refreshProviderLimits(ctx, true);
	});
	pi.on("after_provider_response", (event: any, ctx: any) => {
		const model = ctx.model;
		const provider = String(model?.provider ?? "");
		if (!provider || isLocalModel(model) || event.status < 200 || event.status >= 300) return;
		const subscription = isSubscriptionProvider(model, ctx);
		const parsed = parsePlanLimits(event.headers ?? {}, subscription);
		if (parsed.limits.length === 0) return;
		const existing = limitsByProvider.get(provider);
		// Never let generic RPM/TPM fallback headers overwrite authoritative or dedicated API quotas.
		if (!parsed.authoritative && existing && (existing.source === "headers" || existing.source === "api")) {
			return;
		}
		limitsByProvider.set(provider, {
			limits: parsed.limits,
			updatedAt: Date.now(),
			source: parsed.authoritative ? "headers" : "fallback",
		});
		publish(ctx);
	});
}

function latestAssistantUsage(branch: any[]) {
	for (let index = branch.length - 1; index >= 0; index -= 1) {
		const entry = branch[index];
		if (entry?.type !== "message" || entry.message?.role !== "assistant") continue;
		const message = entry.message;
		if (message.stopReason === "aborted" || message.stopReason === "error") continue;
		const { input = 0, output = 0, cacheRead = 0, cacheWrite = 0 } = message.usage ?? {};
		if (input + output + cacheRead + cacheWrite === 0) continue;
		return {
			counts: { input, output, cacheRead, cacheWrite },
			provider: message.provider,
			model: message.model,
			at: message.timestamp,
		};
	}
	return undefined;
}

function isSubscriptionProvider(model: any, ctx: any): boolean {
	const provider = String(model?.provider ?? "").toLowerCase();
	if (
		provider === "kimi-coding" ||
		provider === "openai-codex" ||
		provider === "openai-chatgpt" ||
		provider === "github-copilot" ||
		provider === "google-ai-ultra" ||
		provider === "zai" ||
		provider === "zai-coding-cn" ||
		provider === "opencode-go" ||
		provider.includes("token-plan")
	) {
		return true;
	}
	try {
		if (ctx.modelRegistry?.isUsingOAuth?.(model)) return true;
	} catch {}
	return false;
}

function supportsRemoteUsage(model: any, ctx: any): boolean {
	const provider = String(model?.provider ?? "").toLowerCase();
	const baseUrl = String(model?.baseUrl ?? "").toLowerCase();
	if (provider === "kimi-coding" || baseUrl.includes("api.kimi.com/coding") || baseUrl.includes("api.kimi.ai/coding")) {
		return true;
	}
	if (provider === "openai-codex" || provider === "openai-chatgpt") return true;
	if (provider === "github-copilot") return true;
	if (provider === "zai" || provider === "zai-coding-cn") return true;
	if (provider === "minimax" || provider === "minimax-cn") return true;
	if (provider === "openrouter") return true;
	if (provider === "anthropic") {
		try {
			return Boolean(ctx.modelRegistry?.isUsingOAuth?.(model));
		} catch {
			return false;
		}
	}
	return false;
}

function clampPercent(value: number): number {
	if (!Number.isFinite(value)) return 0;
	return Math.max(0, Math.min(100, value));
}

function parseNumber(value: unknown): number | undefined {
	if (typeof value === "number") return Number.isFinite(value) ? value : undefined;
	if (typeof value === "string") {
		const trimmed = value.trim().replace(/%$/, "");
		if (!trimmed) return undefined;
		const parsed = Number(trimmed);
		return Number.isFinite(parsed) ? parsed : undefined;
	}
	return undefined;
}

function parseTimestampMs(value: unknown): number | undefined {
	if (typeof value === "number" && Number.isFinite(value) && value > 0) {
		return value < 1e12 ? Math.round(value * 1000) : Math.round(value);
	}
	if (typeof value === "string") {
		const trimmed = value.trim();
		if (!trimmed) return undefined;
		const numeric = Number(trimmed);
		if (Number.isFinite(numeric) && numeric > 0) {
			return numeric < 1e12 ? Math.round(numeric * 1000) : Math.round(numeric);
		}
		const parsed = Date.parse(trimmed);
		if (Number.isFinite(parsed) && parsed > 0) return parsed;
	}
	return undefined;
}

function parseDurationResetMs(value: string | undefined): number | undefined {
	if (!value) return undefined;
	const trimmed = value.trim();
	if (!trimmed) return undefined;
	const num = Number(trimmed);
	if (Number.isFinite(num) && num > 0) {
		if (num > 1e12) return Math.round(num);
		if (num > 1e9) return Math.round(num * 1000);
		return Date.now() + Math.round(num * 1000);
	}
	// Go-style durations such as "1h30m", "45s", "2m10s".
	const regex = /(\d+(?:\.\d+)?)(ms|s|m|h|d)/gi;
	let totalMs = 0;
	let matched = false;
	for (const match of trimmed.matchAll(regex)) {
		matched = true;
		const amount = Number(match[1]);
		const unit = match[2].toLowerCase();
		if (unit === "ms") totalMs += amount;
		else if (unit === "s") totalMs += amount * 1000;
		else if (unit === "m") totalMs += amount * 60_000;
		else if (unit === "h") totalMs += amount * 3_600_000;
		else if (unit === "d") totalMs += amount * 86_400_000;
	}
	if (matched && totalMs > 0) return Date.now() + Math.round(totalMs);
	const parsed = Date.parse(trimmed);
	return Number.isFinite(parsed) && parsed > 0 ? parsed : undefined;
}

function extractOrigin(baseUrl: string | undefined, fallback: string): string {
	if (baseUrl) {
		try {
			return new URL(baseUrl).origin;
		} catch {}
	}
	return fallback;
}

function extractJwtAccountId(token: string): string | undefined {
	try {
		const parts = token.split(".");
		if (parts.length < 2) return undefined;
		const b64 = parts[1].replace(/-/g, "+").replace(/_/g, "/");
		const padded = b64 + "=".repeat((4 - (b64.length % 4)) % 4);
		const json = JSON.parse(Buffer.from(padded, "base64").toString("utf8"));
		const auth = json?.["https://api.openai.com/auth"];
		const id = auth?.chatgpt_account_id ?? json?.chatgpt_account_id;
		return typeof id === "string" && id.length > 0 ? id : undefined;
	} catch {
		return undefined;
	}
}

async function resolveAuth(
	model: any,
	ctx: any,
): Promise<{ token?: string; headers: Record<string, string>; baseUrl?: string }> {
	const resolved = await ctx.modelRegistry?.getApiKeyAndHeaders?.(model);
	if (!resolved || resolved.ok === false) {
		return { headers: {} };
	}
	const headers: Record<string, string> = resolved.headers ?? {};
	let token: string | undefined = typeof resolved.apiKey === "string" ? resolved.apiKey.trim() : undefined;
	if (!token) {
		const authHeader = headers.Authorization ?? headers.authorization;
		if (typeof authHeader === "string") {
			token = authHeader.replace(/^Bearer\s+/i, "").trim();
		}
	}
	return { token: token || undefined, headers, baseUrl: resolved.baseUrl ?? model.baseUrl };
}

async function fetchJson(url: string, headers: Record<string, string>): Promise<any | null> {
	const response = await fetch(url, {
		method: "GET",
		headers: { Accept: "application/json", ...headers },
		signal: AbortSignal.timeout(USAGE_FETCH_TIMEOUT_MS),
	});
	if (!response.ok) return null;
	return await response.json();
}

async function fetchProviderLimits(model: any, ctx: any): Promise<PlanLimit[] | null> {
	const provider = String(model?.provider ?? "").toLowerCase();
	const baseUrl = String(model?.baseUrl ?? "");
	const auth = await resolveAuth(model, ctx);

	// 1. Kimi Code (`kimi-coding` or api.kimi.{com,ai}/coding)
	if (
		provider === "kimi-coding" ||
		baseUrl.toLowerCase().includes("api.kimi.com/coding") ||
		baseUrl.toLowerCase().includes("api.kimi.ai/coding")
	) {
		if (!auth.token) return null;
		const origin = extractOrigin(auth.baseUrl ?? baseUrl, "https://api.kimi.com");
		const json = await fetchJson(`${origin}/coding/v1/usages`, {
			Authorization: `Bearer ${auth.token}`,
			"User-Agent": "KimiCLI/1.0",
		});
		return json ? parseKimiUsages(json) : null;
	}

	// 2. Anthropic Claude Pro / Max OAuth
	if (provider === "anthropic") {
		if (!auth.token) return null;
		const json = await fetchJson("https://api.anthropic.com/api/oauth/usage", {
			Authorization: `Bearer ${auth.token}`,
			"anthropic-beta": "oauth-2025-04-20",
			"User-Agent": "claude-code/2.1.0",
		});
		return json ? parseAnthropicUsage(json) : null;
	}

	// 3. OpenAI Codex / ChatGPT Plus / Pro
	if (provider === "openai-codex" || provider === "openai-chatgpt") {
		if (!auth.token) return null;
		const headers: Record<string, string> = {
			Authorization: `Bearer ${auth.token}`,
			"User-Agent": "pi-gpui/1.0",
		};
		const accountId =
			auth.headers["chatgpt-account-id"] ??
			auth.headers["ChatGPT-Account-Id"] ??
			extractJwtAccountId(auth.token);
		if (accountId) headers["chatgpt-account-id"] = accountId;
		const json = await fetchJson("https://chatgpt.com/backend-api/wham/usage", headers);
		return json ? parseCodexUsage(json) : null;
	}

	// 4. GitHub Copilot
	if (provider === "github-copilot") {
		let ghToken = auth.token;
		if (!ghToken || ghToken.startsWith("tid=")) {
			try {
				const stored = ctx.modelRegistry?.runtime?.authStorage?.get?.("github-copilot");
				if (typeof stored?.refresh === "string" && stored.refresh) {
					ghToken = stored.refresh;
				}
			} catch {}
		}
		if (!ghToken || ghToken.startsWith("tid=")) return null;
		const json = await fetchJson("https://api.github.com/copilot_internal/user", {
			Authorization: `token ${ghToken}`,
			"Editor-Version": "vscode/1.107.0",
			"User-Agent": "GitHubCopilotChat/0.35.0",
		});
		return json ? parseCopilotUsage(json) : null;
	}

	// 5. Z.ai / Zhipu GLM Coding Plan
	if (provider === "zai" || provider === "zai-coding-cn") {
		if (!auth.token) return null;
		const fallback = provider === "zai-coding-cn" ? "https://open.bigmodel.cn" : "https://api.z.ai";
		const origin = extractOrigin(auth.baseUrl ?? baseUrl, fallback);
		const json = await fetchJson(`${origin}/api/monitor/usage/quota/limit`, {
			Authorization: `Bearer ${auth.token}`,
		});
		return json ? parseZaiUsage(json) : null;
	}

	// 6. MiniMax Coding Plan
	if (provider === "minimax" || provider === "minimax-cn") {
		if (!auth.token) return null;
		const fallback = provider === "minimax-cn" ? "https://api.minimaxi.com" : "https://api.minimax.io";
		const origin = extractOrigin(auth.baseUrl ?? baseUrl, fallback);
		const json = await fetchJson(`${origin}/v1/api/openplatform/coding_plan/remains`, {
			Authorization: `Bearer ${auth.token}`,
		});
		return json ? parseMinimaxUsage(json, model?.id) : null;
	}

	// 7. OpenRouter credit / key limit (only if a key limit is configured)
	if (provider === "openrouter") {
		if (!auth.token) return null;
		const json = await fetchJson("https://openrouter.ai/api/v1/key", {
			Authorization: `Bearer ${auth.token}`,
		});
		return json ? parseOpenRouterUsage(json) : null;
	}

	return null;
}

function parseKimiUsages(json: any): PlanLimit[] {
	const limits: PlanLimit[] = [];

	// High-precision ratios from Kimi Code's `usages` block (5h + monthly/weekly).
	const usages = json?.usages;
	if (usages && typeof usages === "object") {
		const addRatio = (entry: any, windowMinutes: number) => {
			if (!entry || typeof entry !== "object") return;
			const ratio = parseNumber(entry.used_ratio ?? entry.usedRatio);
			if (ratio === undefined) return;
			const usedPercent = clampPercent(ratio <= 1 ? ratio * 100 : ratio);
			const resetsAt = parseTimestampMs(entry.reset_time ?? entry.resetTime);
			limits.push({ windowMinutes, usedPercent, resetsAt });
		};
		addRatio(usages.limit_5h, 300);
		addRatio(usages.limit_7d ?? usages.limit_week, 10_080);
		addRatio(usages.limit_month_total ?? usages.limit_month_code ?? usages.limit_month, 43_200);
	}
	if (limits.length > 0) return limits;

	// Fallback: `limits[]` (rolling windows) + top-level `usage` pool.
	if (Array.isArray(json?.limits)) {
		for (const item of json.limits) {
			const detail = item?.detail ?? item;
			const limitVal = parseNumber(detail?.limit);
			if (!limitVal || limitVal <= 0) continue;
			const usedVal = parseNumber(detail?.used);
			const remainingVal = parseNumber(detail?.remaining);
			let usedPercent: number | undefined;
			if (usedVal !== undefined) {
				usedPercent = clampPercent((usedVal / limitVal) * 100);
			} else if (remainingVal !== undefined) {
				usedPercent = clampPercent(((limitVal - remainingVal) / limitVal) * 100);
			}
			if (usedPercent === undefined) continue;
			const duration = parseNumber(item?.window?.duration) ?? 300;
			const unit = String(item?.window?.timeUnit ?? "TIME_UNIT_MINUTE").toUpperCase();
			let windowMinutes = Math.round(duration);
			if (unit.includes("SECOND")) windowMinutes = Math.max(1, Math.round(duration / 60));
			else if (unit.includes("HOUR")) windowMinutes = Math.round(duration * 60);
			else if (unit.includes("DAY")) windowMinutes = Math.round(duration * 1440);
			const resetsAt = parseTimestampMs(detail?.resetTime ?? detail?.reset_time);
			limits.push({ windowMinutes, usedPercent, resetsAt });
		}
	}

	const top = json?.usage;
	if (top && typeof top === "object") {
		const limitVal = parseNumber(top.limit);
		if (limitVal && limitVal > 0) {
			const usedVal = parseNumber(top.used);
			const remainingVal = parseNumber(top.remaining);
			let usedPercent: number | undefined;
			if (usedVal !== undefined) {
				usedPercent = clampPercent((usedVal / limitVal) * 100);
			} else if (remainingVal !== undefined) {
				usedPercent = clampPercent(((limitVal - remainingVal) / limitVal) * 100);
			}
			if (usedPercent !== undefined) {
				const resetsAt = parseTimestampMs(top.resetTime ?? top.reset_time);
				const daysLeft = resetsAt ? (resetsAt - Date.now()) / 86_400_000 : 7;
				const windowMinutes = daysLeft > 8 ? 43_200 : 10_080;
				limits.push({ windowMinutes, usedPercent, resetsAt });
			}
		}
	}

	return limits;
}

function parseAnthropicUsage(json: any): PlanLimit[] {
	const limits: PlanLimit[] = [];
	const pushSlot = (slot: any, windowMinutes: number) => {
		if (!slot || typeof slot !== "object") return;
		const utilization = parseNumber(slot.utilization);
		if (utilization === undefined) return;
		const resetsAt = parseTimestampMs(slot.resets_at ?? slot.resetsAt);
		limits.push({ windowMinutes, usedPercent: clampPercent(utilization), resetsAt });
	};
	pushSlot(json?.five_hour, 300);
	if (json?.seven_day) {
		pushSlot(json.seven_day, 10_080);
	} else {
		pushSlot(json?.seven_day_sonnet ?? json?.seven_day_opus, 10_080);
	}
	return limits;
}

function parseCodexUsage(json: any): PlanLimit[] {
	const limits: PlanLimit[] = [];
	const rate = json?.rate_limit ?? json?.code_review_rate_limit;
	if (!rate || typeof rate !== "object") return limits;
	for (const slot of [rate.primary_window, rate.secondary_window]) {
		if (!slot || typeof slot !== "object") continue;
		const usedPercent = parseNumber(slot.used_percent ?? slot.usedPercent);
		const windowSeconds = parseNumber(slot.limit_window_seconds ?? slot.limitWindowSeconds);
		if (usedPercent === undefined || !windowSeconds) continue;
		const resetAt = parseTimestampMs(slot.reset_at ?? slot.resetAt);
		const resetAfter = parseNumber(slot.reset_after_seconds ?? slot.resetAfterSeconds);
		const resetsAt = resetAt ?? (resetAfter ? Date.now() + Math.round(resetAfter * 1000) : undefined);
		limits.push({
			windowMinutes: Math.max(1, Math.round(windowSeconds / 60)),
			usedPercent: clampPercent(usedPercent),
			resetsAt,
		});
	}
	return limits;
}

function parseCopilotUsage(json: any): PlanLimit[] {
	const limits: PlanLimit[] = [];
	const snapshots = json?.quota_snapshots;
	if (!snapshots || typeof snapshots !== "object") return limits;
	const resetsAt = parseTimestampMs(json?.quota_reset_date_utc ?? json?.quota_reset_date);
	const addSnapshot = (snap: any, label: string) => {
		if (!snap || typeof snap !== "object" || snap.unlimited === true) return;
		const pctRemaining = parseNumber(snap.percent_remaining);
		let usedPercent: number | undefined;
		if (pctRemaining !== undefined) {
			usedPercent = clampPercent(100 - pctRemaining);
		} else {
			const entitlement = parseNumber(snap.entitlement);
			const remaining = parseNumber(snap.remaining);
			if (entitlement && entitlement > 0 && remaining !== undefined) {
				usedPercent = clampPercent(((entitlement - remaining) / entitlement) * 100);
			}
		}
		if (usedPercent !== undefined) {
			limits.push({ windowMinutes: 43_200, usedPercent, resetsAt, label });
		}
	};
	addSnapshot(snapshots.premium_interactions, "Premium");
	if (limits.length === 0) addSnapshot(snapshots.chat, "Chat");
	return limits;
}

function parseZaiUsage(json: any): PlanLimit[] {
	const limits: PlanLimit[] = [];
	const items = json?.data?.limits ?? json?.limits;
	if (!Array.isArray(items)) return limits;
	for (const item of items) {
		if (item?.type && item.type !== "TOKENS_LIMIT") continue;
		const pct = parseNumber(item?.percentage ?? item?.usedPercent);
		if (pct === undefined) continue;
		const unit = parseNumber(item?.unit);
		const windowMinutes = unit === 3 ? 300 : unit === 6 ? 10_080 : unit === 5 ? 43_200 : 300;
		const resetsAt = parseTimestampMs(item?.nextResetTime ?? item?.resetTime);
		limits.push({ windowMinutes, usedPercent: clampPercent(pct), resetsAt });
	}
	return limits;
}

function parseMinimaxUsage(json: any, modelId?: string): PlanLimit[] {
	const limits: PlanLimit[] = [];
	const remains = json?.model_remains;
	if (!Array.isArray(remains) || remains.length === 0) return limits;
	const target =
		remains.find((entry: any) => modelId && String(entry?.model_name ?? "").toLowerCase() === modelId.toLowerCase()) ??
		remains[0];
	if (!target || typeof target !== "object") return limits;

	const intervalPct = parseNumber(target.current_interval_used_percent);
	if (intervalPct !== undefined) {
		limits.push({
			windowMinutes: 300,
			usedPercent: clampPercent(intervalPct),
			resetsAt: parseTimestampMs(target.end_time),
		});
	} else {
		const total = parseNumber(target.current_interval_total_count);
		const remaining = parseNumber(target.current_interval_usage_count);
		if (total && total > 0 && remaining !== undefined) {
			limits.push({
				windowMinutes: 300,
				usedPercent: clampPercent(((total - remaining) / total) * 100),
				resetsAt: parseTimestampMs(target.end_time),
			});
		}
	}

	const weeklyPct = parseNumber(target.current_weekly_used_percent);
	if (weeklyPct !== undefined) {
		limits.push({
			windowMinutes: 10_080,
			usedPercent: clampPercent(weeklyPct),
			resetsAt: parseTimestampMs(target.weekly_end_time),
		});
	}
	return limits;
}

function parseOpenRouterUsage(json: any): PlanLimit[] {
	const data = json?.data ?? json;
	const limit = parseNumber(data?.limit);
	const usage = parseNumber(data?.usage);
	if (!limit || limit <= 0 || usage === undefined) return [];
	return [{ windowMinutes: 0, label: "Quota", usedPercent: clampPercent((usage / limit) * 100) }];
}

/**
 * Subscription and quota limits from provider HTTP response headers:
 * 1. ChatGPT (Codex) `x-codex-*` headers
 * 2. Claude `anthropic-ratelimit-unified-*` headers
 * 3. Explicit percentage or multi-hour/daily/weekly/monthly quota headers
 * 4. Generic `x-ratelimit-limit` / `x-ratelimit-remaining` fallback for
 *    subscription providers that do not expose a dedicated usage endpoint.
 */
function parsePlanLimits(
	raw: Record<string, string>,
	isSubscription = false,
): { authoritative: boolean; limits: PlanLimit[] } {
	const headers = new Map(Object.entries(raw).map(([name, value]) => [name.toLowerCase(), value]));
	const number = (name: string) => parseNumber(headers.get(name));
	const limits: PlanLimit[] = [];

	for (const slot of ["primary", "secondary"]) {
		const windowMinutes = number(`x-codex-${slot}-window-minutes`);
		const usedPercent = number(`x-codex-${slot}-used-percent`);
		if (!windowMinutes || usedPercent === undefined) continue;
		const resetAt = number(`x-codex-${slot}-reset-at`);
		const resetAfter = number(`x-codex-${slot}-reset-after-seconds`);
		const resetsAt = resetAt ? resetAt * 1000 : resetAfter ? Date.now() + resetAfter * 1000 : undefined;
		limits.push({ windowMinutes, usedPercent: clampPercent(usedPercent), resetsAt });
	}
	for (const [slot, windowMinutes] of [
		["5h", 300],
		["7d", 10_080],
	] as const) {
		const utilization = number(`anthropic-ratelimit-unified-${slot}-utilization`);
		if (utilization === undefined) continue;
		const reset = number(`anthropic-ratelimit-unified-${slot}-reset`);
		limits.push({
			windowMinutes,
			usedPercent: clampPercent(utilization <= 1 ? utilization * 100 : utilization),
			resetsAt: reset ? reset * 1000 : undefined,
		});
	}
	if (limits.length > 0) {
		return { authoritative: true, limits };
	}

	// Explicit quota percentage headers emitted by proxies/gateways.
	const explicitPct =
		number("x-quota-used-percent") ?? number("x-ratelimit-used-percent") ?? number("x-usage-percent");
	if (explicitPct !== undefined) {
		const resetsAt = parseDurationResetMs(headers.get("x-quota-reset") ?? headers.get("x-ratelimit-reset"));
		limits.push({ windowMinutes: 0, label: "Quota", usedPercent: clampPercent(explicitPct), resetsAt });
		return { authoritative: true, limits };
	}

	// Windowed rate-limit headers (5h, daily, weekly, monthly).
	for (const [suffix, windowMinutes] of [
		["5h", 300],
		["day", 1_440],
		["daily", 1_440],
		["week", 10_080],
		["weekly", 10_080],
		["month", 43_200],
		["monthly", 43_200],
	] as const) {
		const limitVal = number(`x-ratelimit-limit-${suffix}`) ?? number(`x-quota-limit-${suffix}`);
		const remainingVal = number(`x-ratelimit-remaining-${suffix}`) ?? number(`x-quota-remaining-${suffix}`);
		if (!limitVal || limitVal <= 0 || remainingVal === undefined) continue;
		const resetsAt = parseDurationResetMs(
			headers.get(`x-ratelimit-reset-${suffix}`) ?? headers.get(`x-quota-reset-${suffix}`),
		);
		limits.push({
			windowMinutes,
			usedPercent: clampPercent(((limitVal - remainingVal) / limitVal) * 100),
			resetsAt,
		});
	}
	if (limits.length > 0) {
		return { authoritative: true, limits };
	}

	// Fallback for subscription providers with only standard rate-limit headers.
	if (isSubscription) {
		for (const [limitKey, remKey, resetKey] of [
			["x-ratelimit-limit-tokens", "x-ratelimit-remaining-tokens", "x-ratelimit-reset-tokens"],
			["anthropic-ratelimit-tokens-limit", "anthropic-ratelimit-tokens-remaining", "anthropic-ratelimit-tokens-reset"],
			["x-ratelimit-limit-requests", "x-ratelimit-remaining-requests", "x-ratelimit-reset-requests"],
			["x-ratelimit-limit", "x-ratelimit-remaining", "x-ratelimit-reset"],
			["ratelimit-limit", "ratelimit-remaining", "ratelimit-reset"],
		] as const) {
			const limitVal = number(limitKey);
			const remainingVal = number(remKey);
			if (!limitVal || limitVal <= 0 || remainingVal === undefined) continue;
			const resetsAt = parseDurationResetMs(headers.get(resetKey));
			limits.push({
				windowMinutes: 0,
				label: "Quota",
				usedPercent: clampPercent(((limitVal - remainingVal) / limitVal) * 100),
				resetsAt,
			});
			break;
		}
	}

	return { authoritative: false, limits };
}

function isLocalModel(model: any): boolean {
	const provider = String(model?.provider ?? "").toLowerCase();
	if (
		provider === "local" ||
		provider === "ollama" ||
		provider === "lmstudio" ||
		provider === "lm-studio" ||
		provider === "llamacpp" ||
		provider === "llama-cpp" ||
		provider === "llama.cpp" ||
		provider === "vllm" ||
		provider === "sglang" ||
		provider === "mlx" ||
		provider.endsWith("-local") ||
		provider.endsWith("_local") ||
		provider.startsWith("local-") ||
		provider.startsWith("local_")
	) {
		return true;
	}
	const baseUrl = String(model?.baseUrl ?? "").trim();
	if (!baseUrl) return false;
	try {
		const host = new URL(baseUrl).hostname.toLowerCase().replace(/^\[|\]$/g, "");
		if (
			host === "localhost" ||
			host === "0.0.0.0" ||
			host === "::1" ||
			host.startsWith("127.") ||
			host.startsWith("10.") ||
			host.startsWith("192.168.") ||
			host.endsWith(".local") ||
			host.endsWith(".localhost") ||
			host.endsWith(".lan")
		) {
			return true;
		}
		const match172 = /^172\.(\d+)\./.exec(host);
		if (match172) {
			const second = Number(match172[1]);
			if (second >= 16 && second <= 31) return true;
		}
	} catch {}
	return false;
}

function summarizeToolCall(toolName: string, input: any): string {
	if (!input || typeof input !== "object") return toolName;
	if (typeof input.command === "string" && input.command.trim()) {
		const cmd = input.command.trim();
		return cmd.length > 240 ? `${cmd.slice(0, 240)}…` : cmd;
	}
	if (typeof input.path === "string" && input.path.trim()) {
		return input.path.trim();
	}
	try {
		const json = JSON.stringify(input);
		return json.length > 240 ? `${json.slice(0, 240)}…` : json;
	} catch {
		return toolName;
	}
}
