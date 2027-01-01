//! Chat — builds the request for a question: the campaign first and the
//! conversation after it, because providers charge less for a beginning
//! they've seen before. When it's too much, the least useful parts go.

use super::campaign_text::{CampaignText, Piece};
use super::relevance::related_to;
use super::size::estimate_tokens;
use super::{CampaignRecords, Ending, Exchange, Prompt, Sources, TooLong, instructions};

/// Something that can be left out, by its place in its list.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Note(usize),
    Earlier(usize),
    Recap(usize),
}

/// Fits everything that isn't private into `limit` tokens, and says what was used.
pub fn chat_prompt(
    records: &CampaignRecords,
    conversation: &[Exchange],
    question: &str,
    limit: usize,
) -> Result<(Prompt, Sources), TooLong> {
    let mut campaign = CampaignText::new(records);
    let earlier = earlier_messages(conversation);
    let notes = std::mem::take(&mut campaign.notes);
    let recaps = std::mem::take(&mut campaign.recaps);

    let always_sent = [instructions::CHAT, &campaign.write(), question];
    let mut size: usize = always_sent.iter().map(|text| estimate_tokens(text)).sum();
    let optional = least_useful_first(&notes, &recaps, &earlier, question);
    size += optional.iter().map(|(_, tokens)| tokens).sum::<usize>();
    let mut left_out = Vec::new();
    for (part, tokens) in optional {
        if size <= limit {
            break;
        }
        size -= tokens;
        left_out.push(part);
    }
    if size > limit {
        return Err(TooLong);
    }

    let is_sent = |part: Part| !left_out.contains(&part);
    let (notes, dropped_notes) = split(notes, |index| is_sent(Part::Note(index)));
    let (recaps, dropped_recaps) = split(recaps, |index| is_sent(Part::Recap(index)));
    let (earlier, dropped_earlier) = split(earlier, |index| is_sent(Part::Earlier(index)));
    campaign.notes = notes;
    campaign.recaps = recaps;

    let sources = Sources {
        has_brief: !campaign.brief.is_empty(),
        characters: titles(&campaign.characters),
        recaps: titles(&campaign.recaps),
        notes: titles(&campaign.notes),
        left_out: [titles(&dropped_notes), titles(&dropped_recaps)].concat(),
        earlier_left_out: dropped_earlier.len(),
    };
    let prompt = Prompt {
        instructions: instructions::CHAT.to_owned(),
        reference: campaign.write(),
        earlier,
        question: question.to_owned(),
    };
    Ok((prompt, sources))
}

/// Leaves out replies with nothing in them, and questions the provider has
/// declined, which would make it more likely to decline the next one too.
fn earlier_messages(conversation: &[Exchange]) -> Vec<(String, String)> {
    conversation
        .iter()
        .filter(|exchange| exchange.ending != Ending::Declined && !exchange.reply.is_empty())
        .map(|exchange| (exchange.question.clone(), exchange.reply.clone()))
        .collect()
}

/// Every part that can be left out with its size in tokens: notes that seem
/// unrelated to the question, then earlier messages, then the other notes, then
/// recaps. Within each of those, the oldest come first.
fn least_useful_first(
    notes: &[Piece],
    recaps: &[Piece],
    earlier: &[(String, String)],
    question: &str,
) -> Vec<(Part, usize)> {
    let note_texts: Vec<String> = notes.iter().map(|note| note.text.clone()).collect();
    let is_related = related_to(question, &note_texts);
    let mut by_age: Vec<usize> = (0..notes.len()).collect();
    by_age.sort_by_key(|&index| notes[index].updated_at);
    let (related, unrelated): (Vec<usize>, Vec<usize>) =
        by_age.into_iter().partition(|&index| is_related[index]);

    let size_of = |part: Part| match part {
        Part::Note(index) => estimate_tokens(&notes[index].text),
        Part::Recap(index) => estimate_tokens(&recaps[index].text),
        Part::Earlier(index) => {
            estimate_tokens(&earlier[index].0) + estimate_tokens(&earlier[index].1)
        }
    };
    unrelated
        .into_iter()
        .map(Part::Note)
        .chain((0..earlier.len()).map(Part::Earlier))
        .chain(related.into_iter().map(Part::Note))
        .chain((0..recaps.len()).map(Part::Recap))
        .map(|part| (part, size_of(part)))
        .collect()
}

fn titles(pieces: &[Piece]) -> Vec<String> {
    pieces.iter().map(|piece| piece.title.clone()).collect()
}

/// Splits a list into the items to keep and the rest, by their place in it.
fn split<Item>(items: Vec<Item>, is_kept: impl Fn(usize) -> bool) -> (Vec<Item>, Vec<Item>) {
    let (kept, dropped): (Vec<_>, Vec<_>) = items
        .into_iter()
        .enumerate()
        .partition(|(index, _)| is_kept(*index));
    let without_index = |items: Vec<(usize, Item)>| items.into_iter().map(|(_, item)| item);
    (
        without_index(kept).collect(),
        without_index(dropped).collect(),
    )
}

#[cfg(test)]
mod tests;
