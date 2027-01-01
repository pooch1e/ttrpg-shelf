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

/** Attach to the element that grows. Attaching it moves to the end. */
export function followEnd(content: HTMLElement) {
  const scroller = scrollerAround(content);
  let isFollowing = true;
  let lastTop = scroller.scrollTop;

  const onscroll = () => {
    const top = scroller.scrollTop;
    const isAtEnd = scroller.scrollHeight - scroller.clientHeight - top < SLACK_IN_PIXELS;
    // Being short of the end isn't enough to stop: more text can arrive before this runs.
    if (top < lastTop) isFollowing = isAtEnd;
    else if (isAtEnd) isFollowing = true;
    lastTop = top;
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
