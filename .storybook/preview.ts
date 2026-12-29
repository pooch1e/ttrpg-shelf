/**
 * Storybook preview — gives every story the app's real base styles, a light
 * and dark switch, and automatic accessibility checks.
 */
import type { Preview } from "@storybook/sveltekit";
import "../src/app.css";
import "./preview.css";

const preview: Preview = {
  tags: ["autodocs"],
  globalTypes: {
    theme: {
      description: "Theme",
      toolbar: {
        icon: "mirror",
        dynamicTitle: true,
        items: [
          { value: "light", title: "Light", icon: "sun" },
          { value: "dark", title: "Dark", icon: "moon" },
        ],
      },
    },
  },
  initialGlobals: { theme: "light" },
  decorators: [
    (story, { globals }) => {
      document.documentElement.dataset.theme = globals.theme;
      return story();
    },
  ],
  parameters: {
    // The theme switch sets the background; the built-in picker would fight it.
    backgrounds: { disable: true },
    a11y: { test: "error" },
    options: {
      storySort: {
        order: ["Design system", ["Overview", "Comparison", "Tokens", "Research", ["Obsidian", "Notion"]], "Components", "Screens"],
      },
    },
  },
};

export default preview;
