/**
 * Plan limits for Pi GPUI.
 *
 * Asks the provider of the model in use how much of the plan is used and
 * hands the answer to the app through `setStatus("pi-gpui:limits", ...)`. The
 * app shows it in the bar at the bottom and in the context popover. What is not
 * a limit (the plan, credits, money spent) goes to a section of its own in the
 * popover, through `setStatus("pi-gpui:section:usage-limits", ...)`.
 *
 * To ask, it sends the login or API key that pi has for that provider, to that
 * provider only (the addresses are in `PROVIDERS`). Nothing else is sent,
 * and nothing is stored. Most of these addresses are not documented, so they
 * can change or stop working.
 *
 * It asks when a session starts, when the model changes and when pi has
 * finished, at most once a minute.
 */
const STATUS_KEY = "pi-gpui:limits";
const SECTION_KEY = "pi-gpui:section:usage-limits";
const TIMEOUT_MS = 8_000;
const MIN_INTERVAL_MS = 60_000;

type PlanLimit = {
	/** Length of the window; 0 when there is none (then give a label). */
	windowMinutes: number;
	/** 0 to 100. */
	usedPercent: number;
	/** Unix milliseconds. */
	resetsAt?: number;
	label?: string;
};

/** A line of the section in the popover. */
type Row = { label: string; value: string };

type Usage = { limits: PlanLimit[]; title: string; rows: Row[] };

export default function (pi: any) {
	const askedAt = new Map<string, number>();
	/** The last answer of each provider. */
	const known = new Map<string, Usage>();

	const show = (ctx: any) => {
		const provider = String(ctx.model?.provider);
		const usage = known.get(provider);
		if (usage) ctx.ui.setStatus(STATUS_KEY, JSON.stringify({ provider, limits: usage.limits }));
		// Without a text the section goes away, as with a model of another provider.
		const section = usage?.rows.length ? JSON.stringify({ title: usage.title, rows: usage.rows }) : undefined;
		ctx.ui.setStatus(SECTION_KEY, section);
	};

	const refresh = async (ctx: any) => {
		// Only the app reads this status; in a terminal it would be noise.
		if (ctx.mode !== "rpc" || !ctx.model) return;
		const model = ctx.model;
		const provider = String(model.provider);
		show(ctx);
		if (Date.now() - (askedAt.get(provider) ?? 0) < MIN_INTERVAL_MS) return;
		askedAt.set(provider, Date.now());
		try {
			const usage = await askProvider(model, ctx);
			if (!usage) return;
			known.set(provider, usage);
			show(ctx);
		} catch {
			// Offline or a changed answer: the app keeps what it has.
		}
	};

	// Not awaited, so pi never waits for a provider.
	for (const event of ["session_start", "model_select", "agent_settled"]) {
		pi.on(event, (_event: unknown, ctx: any) => void refresh(ctx));
	}
}

/** Where a provider says how much is used, and how to read it. */
type Provider = {
	url: string;
	parse: (json: any, model: string) => PlanLimit[];
	/** The section in the popover, for providers that say more than limits. */
	title?: string;
	rows?: (json: any) => Row[];
};

const PROVIDERS: Record<string, Provider> = {
	"kimi-coding": { url: "https://api.kimi.com/coding/v1/usages", parse: parseKimiUsages },
	anthropic: {
		url: "https://api.anthropic.com/api/oauth/usage",
		parse: parseAnthropicUsage,
		title: "Claude",
		rows: anthropicRows,
	},
	"openai-codex": {
		url: "https://chatgpt.com/backend-api/wham/usage",
		parse: parseCodexUsage,
		title: "ChatGPT",
		rows: codexRows,
	},
	zai: { url: "https://api.z.ai/api/monitor/usage/quota/limit", parse: parseZaiUsage },
	"zai-coding-cn": { url: "https://open.bigmodel.cn/api/monitor/usage/quota/limit", parse: parseZaiUsage },
	minimax: { url: "https://api.minimax.io/v1/api/openplatform/coding_plan/remains", parse: parseMinimaxUsage },
	"minimax-cn": { url: "https://api.minimaxi.com/v1/api/openplatform/coding_plan/remains", parse: parseMinimaxUsage },
	openrouter: {
		url: "https://openrouter.ai/api/v1/key",
		parse: parseOpenRouterUsage,
		title: "OpenRouter",
		rows: openRouterRows,
	},
};

/** What is used, or nothing when there is no way to ask. */
async function askProvider(model: any, ctx: any): Promise<Usage | undefined> {
	const provider = PROVIDERS[model.provider];
	if (!provider) return undefined;
	// An API key of Anthropic has no plan.
	if (model.provider === "anthropic" && !ctx.modelRegistry.isUsingOAuth(model)) return undefined;
	const auth = await ctx.modelRegistry.getApiKeyAndHeaders(model);
	const token = auth?.ok ? auth.apiKey || extractBearerToken(auth.headers) : undefined;
	if (!token) return undefined;
	// Only where pi sends this key anyway: behind a proxy it is not the provider's.
	if (new URL(auth.baseUrl ?? model.baseUrl).host !== new URL(provider.url).host) return undefined;

	const headers: Record<string, string> = {};
	if (model.provider === "anthropic") headers["anthropic-beta"] = "oauth-2025-04-20";
	if (model.provider === "openai-codex") {
		const account = extractJwtAccountId(token);
		if (account) headers["chatgpt-account-id"] = account;
	}
	const json = await get(provider.url, token, headers);
	return { limits: provider.parse(json, model.id), title: provider.title ?? "", rows: provider.rows?.(json) ?? [] };
}

async function get(url: string, token: string, headers: Record<string, string>): Promise<any> {
	const response = await fetch(url, {
		headers: {
			Accept: "application/json",
			Authorization: `Bearer ${token}`,
			"User-Agent": "pi-gpui-usage-limits",
			...headers,
		},
		// The token goes to this address and nowhere else.
		redirect: "error",
		signal: AbortSignal.timeout(TIMEOUT_MS),
	});
	if (!response.ok) throw new Error(`${response.status}`);
	return await response.json();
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

function anthropicRows(json: any): Row[] {
	const rows: Row[] = [];
	// Some plans count a model on its own too.
	for (const [slot, label] of [
		[json?.seven_day_opus, "Opus, weekly"],
		[json?.seven_day_sonnet, "Sonnet, weekly"],
	]) {
		const used = parseNumber(slot?.utilization);
		if (used !== undefined) rows.push({ label, value: `${Math.round(clampPercent(used))}%` });
	}
	const extra = json?.extra_usage;
	const spent = parseNumber(extra?.used_credits);
	if (extra?.is_enabled && spent !== undefined) {
		// In cents. No limit means the person did not set one.
		const limit = parseNumber(extra.monthly_limit);
		rows.push({ label: "Extra usage", value: dollars(spent / 100) + (limit ? ` of ${dollars(limit / 100)}` : "") });
	}
	return rows;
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

function codexRows(json: any): Row[] {
	const rows: Row[] = [];
	const plan = json?.plan_type;
	if (typeof plan === "string" && plan) {
		rows.push({ label: "Plan", value: plan.charAt(0).toUpperCase() + plan.slice(1) });
	}
	const credits = json?.credits;
	const balance = parseNumber(credits?.balance);
	if (credits?.unlimited) rows.push({ label: "Credits", value: "Unlimited" });
	else if (credits?.has_credits && balance !== undefined) {
		rows.push({ label: "Credits left", value: String(Math.round(balance * 100) / 100) });
	}
	return rows;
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
	return [{ windowMinutes: 0, label: "Key limit", usedPercent: clampPercent((usage / limit) * 100) }];
}

function openRouterRows(json: any): Row[] {
	const data = json?.data ?? json;
	const rows: Row[] = [];
	for (const [value, label] of [
		[data?.usage_daily, "Spent today"],
		[data?.usage_monthly, "Spent this month"],
		[data?.limit_remaining, "Left on this key"],
	]) {
		const amount = parseNumber(value);
		if (amount !== undefined) rows.push({ label, value: dollars(amount) });
	}
	return rows;
}

function dollars(amount: number): string {
	return `$${amount.toFixed(2)}`;
}

function extractBearerToken(headers: Record<string, string> | undefined): string | undefined {
	if (!headers || typeof headers !== "object") return undefined;
	for (const [key, value] of Object.entries(headers)) {
		if (key.toLowerCase() !== "authorization" || typeof value !== "string") continue;
		const match = value.trim().match(/^Bearer\s+(.+)$/i);
		if (match?.[1]) return match[1].trim();
	}
	return undefined;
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
