/**
 * composer — what the chat box does with typing: the openings its buttons put
 * in, and the key that sends.
 */
export const OPENINGS: { label: string; text: string }[] = [
  { label: "Place", text: "Describe this place: " },
  { label: "Scene", text: "Set this scene: " },
  { label: "NPC", text: "Invent an NPC: " },
  { label: "Recall", text: "What do my notes say about " },
];

/** Puts an opening before what's typed, in place of any other. */
export function withOpening(opening: string, question: string): string {
  const previous = OPENINGS.find(({ text }) => question.startsWith(text));
  return opening + question.slice(previous?.text.length ?? 0);
}

/** Enter sends and Shift+Enter starts a new line. */
export function isSendKey(event: Pick<KeyboardEvent, "key" | "shiftKey" | "isComposing" | "keyCode">): boolean {
  // Safari's engine gives 229 to the Enter that ends composing a word.
  const isChoosingWord = event.isComposing || event.keyCode === 229;
  return event.key === "Enter" && !event.shiftKey && !isChoosingWord;
}
