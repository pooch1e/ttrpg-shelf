/**
 * follow-end — keeps the newest text in view while a reply is being written,
 * without pulling anyone back who has scrolled up or is using an older reply.
 */

/** How far from the end still counts as being there. */
const SLACK_IN_PIXELS = 24;

function scrollerAround(element: HTMLElement): HTMLElement {
  const parent = element.parentElement;
  if (!parent || ["auto", "scroll"].includes(getComputedStyle(element).overflowY)) return element;
  return scrollerAround(parent);
}

/** Attach to the element that grows. It starts at the end. */
export function followEnd(content: HTMLElement) {
  const scroller = scrollerAround(content);
  let isFollowing = true;

  const onscroll = () => {
    isFollowing = scroller.scrollHeight - scroller.clientHeight - scroller.scrollTop < SLACK_IN_PIXELS;
  };
  const onclick = () => (isFollowing = false);
  const observer = new ResizeObserver(() => {
    if (isFollowing) scroller.scrollTop = scroller.scrollHeight;
  });

  scroller.addEventListener("scroll", onscroll, { passive: true });
  content.addEventListener("click", onclick);
  observer.observe(content);
  return () => {
    scroller.removeEventListener("scroll", onscroll);
    content.removeEventListener("click", onclick);
    observer.disconnect();
  };
}
