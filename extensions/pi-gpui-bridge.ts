/**
 * Pi GPUI bridge.
 *
 * Pi GPUI loads this file with `pi --mode rpc --extension <path>` for its
 * own pi processes only; nothing is installed. It fills two gaps in pi's RPC
 * protocol:
 *
 * 1. Moving within the session tree: the app sends
 *    `/pi-gpui-navigate <entryId> [summarize]` as a prompt and reloads the
 *    transcript when pi answers "handled".
 * 2. Usage details for the context popover: the last turn's tokens, the
 *    prompt cache lifetime, whether the provider bills a subscription, and
 *    plan limits from provider response headers. They are published as JSON
 *    through `setStatus("pi-gpui:usage", ...)`, which RPC forwards.
 * 3. Execution guardrail mode (`auto` / `ask` / `plan`): the app sends
 *    `/pi-gpui-mode <mode>` as an internal command; `ask` asks for confirmation
 *    via `ctx.ui.confirm` before mutating tools (`edit`, `write`, `bash`,
 *    `powershell`, custom tools) and `plan` blocks mutating tools altogether.
 */
const STATUS_KEY = "pi-gpui:usage";
const READ_ONLY_TOOLS = new Set(["read", "grep", "find", "ls"]);

type PlanLimit = { windowMinutes: number; usedPercent: number; resetsAt?: number };
type ExecutionMode = "auto" | "ask" | "plan";

export default function (pi: any) {
	let limits: { provider: string; limits: PlanLimit[] } | undefined;
	let executionMode: ExecutionMode = "auto";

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
			let subscription = model.provider === "kimi-coding";
			try {
				subscription ||= Boolean(ctx.modelRegistry?.isUsingOAuth?.(model));
			} catch {}
			ctx.ui.setStatus(
				STATUS_KEY,
				JSON.stringify({
					subscription,
					local: isLocalModel(model),
					lastTurn: last?.counts,
					cacheSeconds: model.promptCache?.[retention],
					cacheTouchedAt: touchedAt,
					limits: limits && limits.provider === model.provider ? limits.limits : undefined,
				}),
			);
		} catch {}
	};

	pi.on("session_start", (_event: unknown, ctx: any) => publish(ctx));
	pi.on("model_select", (_event: unknown, ctx: any) => publish(ctx));
	pi.on("agent_settled", (_event: unknown, ctx: any) => publish(ctx));
	pi.on("after_provider_response", (event: any, ctx: any) => {
		const provider = ctx.model?.provider;
		if (!provider || event.status < 200 || event.status >= 300) return;
		const parsed = parsePlanLimits(event.headers ?? {});
		if (parsed.length === 0) return;
		limits = { provider, limits: parsed };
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

/** Subscription limits: ChatGPT (Codex) and Claude unified rate-limit headers. */
function parsePlanLimits(raw: Record<string, string>): PlanLimit[] {
	const headers = new Map(Object.entries(raw).map(([name, value]) => [name.toLowerCase(), value]));
	const number = (name: string) => {
		const value = headers.get(name);
		if (value === undefined || value.trim() === "") return undefined;
		const parsed = Number(value);
		return Number.isFinite(parsed) ? parsed : undefined;
	};
	const limits: PlanLimit[] = [];
	for (const slot of ["primary", "secondary"]) {
		const windowMinutes = number(`x-codex-${slot}-window-minutes`);
		const usedPercent = number(`x-codex-${slot}-used-percent`);
		if (!windowMinutes || usedPercent === undefined) continue;
		const resetAt = number(`x-codex-${slot}-reset-at`);
		const resetAfter = number(`x-codex-${slot}-reset-after-seconds`);
		const resetsAt = resetAt ? resetAt * 1000 : resetAfter ? Date.now() + resetAfter * 1000 : undefined;
		limits.push({ windowMinutes, usedPercent, resetsAt });
	}
	for (const [slot, windowMinutes] of [["5h", 300], ["7d", 10080]] as const) {
		const utilization = number(`anthropic-ratelimit-unified-${slot}-utilization`);
		if (utilization === undefined) continue;
		const reset = number(`anthropic-ratelimit-unified-${slot}-reset`);
		limits.push({ windowMinutes, usedPercent: utilization * 100, resetsAt: reset ? reset * 1000 : undefined });
	}
	return limits;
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
