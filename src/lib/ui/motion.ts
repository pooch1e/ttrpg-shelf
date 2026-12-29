/**
 * motion — the few entrance and exit animations the app uses. Each one drops
 * its movement, but keeps its fade, when the system asks for reduced motion.
 */
import { prefersReducedMotion } from "svelte/motion";
import { cubicOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

interface PopOptions {
  /** False for keyboard-triggered changes, which should always be instant. */
  animate?: boolean;
  duration?: number;
}

/** Fades and grows a floating panel out of its transform-origin. */
export function pop(_node: Element, { animate = true, duration = 150 }: PopOptions = {}): TransitionConfig {
  if (!animate) return { duration: 0 };
  const still = prefersReducedMotion.current;
  return {
    duration,
    easing: cubicOut,
    css: (t) => `opacity: ${t};${still ? "" : ` transform: scale(${0.96 + 0.04 * t});`}`,
  };
}

/** Fades a toast in while it rises 8px. */
export function rise(_node: Element, { duration = 200 }: { duration?: number } = {}): TransitionConfig {
  const still = prefersReducedMotion.current;
  return {
    duration,
    easing: cubicOut,
    css: (t, u) => `opacity: ${t};${still ? "" : ` transform: translateY(${8 * u}px);`}`,
  };
}
