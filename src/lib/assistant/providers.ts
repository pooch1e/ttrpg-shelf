/**
 * providers — the companies the assistant can use, with the models, links and
 * privacy facts to show for each. The facts were checked in January 2027.
 */
import type { ProviderId } from "#lib/api.ts";

export interface Provider {
  id: ProviderId;
  name: string;
  /** Who receives the text. */
  company: string;
  /** Cheapest first, which is the default. */
  models: { id: string; label: string }[];
  /** What happens to text sent to it, in one or two sentences. */
  privacy: string;
  keyUrl: string;
  billingUrl: string;
}

export const PROVIDERS: Record<ProviderId, Provider> = {
  claude: {
    id: "claude",
    name: "Claude",
    company: "Anthropic",
    models: [
      { id: "claude-haiku-5-5", label: "Haiku 5.5, cheapest" },
      { id: "claude-sonnet-5-6", label: "Sonnet 5.6, better writing" },
    ],
    privacy: "Anthropic's terms say it doesn't train on text sent this way.",
    keyUrl: "https://platform.claude.com/settings/keys",
    billingUrl: "https://platform.claude.com/settings/billing",
  },
  deepseek: {
    id: "deepseek",
    name: "DeepSeek",
    company: "DeepSeek",
    models: [{ id: "deepseek-flash", label: "Flash" }],
    privacy: "DeepSeek is in China, and its policy lets it use what you send to improve its models.",
    keyUrl: "https://platform.deepseek.com/api_keys",
    billingUrl: "https://platform.deepseek.com/top_up",
  },
};
