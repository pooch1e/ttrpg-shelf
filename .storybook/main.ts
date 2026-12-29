/**
 * Storybook configuration — finds stories beside their components and the
 * documentation pages in src/stories, and serves the comparison page that
 * the design system was chosen from.
 */
import type { StorybookConfig } from "@storybook/sveltekit";

const config: StorybookConfig = {
  framework: "@storybook/sveltekit",
  stories: ["../src/**/*.mdx", "../src/**/*.stories.svelte"],
  addons: ["@storybook/addon-svelte-csf", "@storybook/addon-docs", "@storybook/addon-a11y"],
  staticDirs: [{ from: "../docs/design-system/comparison", to: "/comparison" }],
  core: { disableTelemetry: true },
};

export default config;
