/**
 * motion — the few entrance and exit animations the app uses. Each one drops
 * its movement, but keeps its fade, when the system asks for reduced motion.
 */
import { prefersReducedMotion } from "svelte/motion";
import { cubicOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

interface SlideOptions {
  /** False for keyboard-triggered changes, which should always be instant. */
  animate?: boolean;
  duration?: number;
}

/** Fades a side sheet's content in while it slides 12px from the right. */
export function slideIn(_node: Element, { animate = true, duration = 180 }: SlideOptions = {}): TransitionConfig {
  if (!animate) return { duration: 0 };
  const still = prefersReducedMotion.current;
  return {
    duration,
    easing: cubicOut,
    css: (t, u) => `opacity: ${t};${still ? "" : ` transform: translateX(${12 * u}px);`}`,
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
