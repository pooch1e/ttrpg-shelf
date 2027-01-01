# Spec: Game invitations

Schedule the next session in Shelf, invite the players through Google Calendar and see who's coming. Later, send a designed email with the recap in it.

- **Issue:** [#16](https://github.com/pooch1e/ttrpg-shelf/issues/16)
- **Status:** stretch goal, agreed, not started
- **Related:** [Assistant](assistant.md), which writes the player recap

## The problem

Getting everyone to the table happens in a group chat, a calendar and somebody's memory. Shelf already knows the campaign, the session number and what happened last time, but not when you're next playing or who can come.

## What we're building

- A **player list** for each campaign, with names and email addresses.
- **Schedule** on a session: set a time and place, tick who's invited, and send. Google emails the invitations.
- **Replies** beside each name: yes, no, maybe or nothing yet.
- Later, your own **HTML email** with the recap and the details, sent from your Gmail address.

## Decisions

These were agreed in a design session in January 2027.

| # | Decision | Why |
|---|---|---|
| 1 | **Google Calendar sends the invitations first.** Our own email comes later. | Calendar handles delivery, reminders, time zones and replies. It also avoids asking for Gmail access until it's needed. |
| 2 | **Players belong to a campaign**, with a name and email each. | You type an address once. Guests without a character can be invited, and nobody is listed twice for having two characters. |
| 3 | **Only the player recap can be included**, never the GM's. | It's the part written to be safe for players. |
| 4 | **Addresses are never sent to an AI provider.** | The assistant doesn't need them. |

### Defaults, not yet discussed

Each of these is easy to change in review.

- It's a **Players** add-on of its own, off at first, with the Google sign-in in its settings.
- Nothing is sent without a preview and a second press.
- Changing the time or cancelling asks whether to tell everyone.
- If the time was changed in Google Calendar, Shelf shows both and lets you choose.
- The email has one good template with editable text, not a template designer.

## How it works for you

### Setting up, once

Shelf isn't a published app, so you create your own Google sign-in details. It should take about ten minutes, and needs a written guide.

1. Create a Google Cloud project in **Personal mode**, with a **Desktop app** client, and turn on the Calendar API.
2. Paste the client ID and secret into Shelf's settings.
3. Press **Connect Google**. Your browser opens, you agree, and you come back to Shelf.

**Personal mode suits this well.** [Google's help](https://support.google.com/cloud/answer/7454865) says it's for an app only you use. It needs no review, shows no "unverified app" warning and doesn't sign you out every seven days. Only the account that created it can sign in, and the choice can't be undone, so use a new project. Your players don't need to set anything up.

### Scheduling

```
┌ Schedule session 4 ──────────┐
│ Date  [Tue 19 Jan 2027]      │
│ From  [19:00]  For [3 h 30]  │
│ Where [Sam's, or a link    ] │
│                              │
│ Invite                       │
│ ☑ Priya      Yes             │
│ ☑ Sam        No reply yet    │
│ ☐ Aleksandra                 │
│                              │
│ Message                      │
│ ┌──────────────────────────┐ │
│ │ Bring snacks.            │ │
│ └──────────────────────────┘ │
│ ☑ Add the recap of session 3 │
│                              │
│ [Preview and send]           │
└──────────────────────────────┘
```

- Everyone on the list is ticked to start with.
- The recap is a copy you can edit here. If session 3 has no player recap, the box isn't offered.
- Replies are fetched when you open this screen, or with **Refresh**.

### When something goes wrong

| What happened | What you see |
|---|---|
| Google access was removed or expired | **Connect again**, with what you typed kept |
| Offline | Nothing is sent, and what you typed is kept |
| An address isn't valid | Marked beside the name, before sending |
| The event was deleted in Google Calendar | Says so, and offers to create it again |
| The connection dropped while sending | Shelf checks whether the event exists before trying again, so nobody is invited twice |

## The HTML email (slice 3)

- **One template:** campaign name, session number, date and place, your message, the recap and a link to the calendar event.
- It's built with the simple layout and inline styles that mail apps support, with a plain-text version alongside.
- No tracking, remote images or scripts. Anything you type is escaped, so a stray `<` can't break it.
- The preview is the real email, shown in a sealed frame.
- Each player gets their own copy. If some fail, Shelf names them and can resend to just those.
- Players will then get two emails, Google's invitation and yours. Settings let you turn Google's off, and the event still appears in their calendar.

## Architecture

```
 Players sheet ──invoke()──▶ Tauri commands ──▶ shelf-core ──▶ SQLite: players, times, event IDs
                                  │
                                  ▼
                            shelf-google ──HTTPS──▶ Google sign-in, Calendar and, later, Gmail
                                  ▲
                                  └── sign-in tokens from the macOS Keychain
```

- **A new crate, `shelf-google`**, holds the sign-in, Calendar and Gmail calls behind a small trait, as the assistant does for providers.
- **Signing in** uses [Google's flow for desktop apps](https://developers.google.com/identity/protocols/oauth2/native-app): the system browser, a temporary address on this Mac to return to, and PKCE. Google doesn't treat a desktop client's secret as secret, but it goes in the Keychain with the tokens anyway.
- **Ask for as little as possible.** `calendar.events.owned` lets Shelf manage events on calendars you own. Slice 3 adds `gmail.send`, which can send but not read mail. It's asked for only when you turn that on.
- **Sending invitations** is an [event with guests](https://developers.google.com/workspace/calendar/api/v3/reference/events/insert) and `sendUpdates` set to `all`. Each guest's `responseStatus` gives their reply.
- **Shelf chooses the event's ID** and saves it before sending, so a retry can't create a second event.
- **Building the event and the email are pure functions** that can be tested without Google.
- **Disconnect** cancels Shelf's access with Google and deletes the tokens.

### Data

In the existing database, as migrations added to the end of the list.

| Where | What | Notes |
|---|---|---|
| `players` | Campaign, name, email | Deleted with the campaign |
| `sessions` | Adds start time, time zone, length and place | All optional. A session today has only a date, labelled "Date played", which needs rewording |
| `invitations` | Session, Google event ID, when sent | One per session |
| `invitation_guests` | Invitation, player, latest reply, when checked | So replies show while offline |

Deleting a session or campaign with an invitation asks whether to cancel the event too.

## Slices

### 1. Player list and session times

*Blocked by: nothing. Needs no Google account.*

- [ ] I can add, edit and remove players for a campaign.
- [ ] I can give a session a time, length and place.
- [ ] A test proves that addresses are never in an assistant request.

### 2. Google Calendar invitations

*Blocked by: 1.*

- [ ] A written guide gets someone from no Google Cloud project to connected.
- [ ] I can connect and disconnect Google, and stay connected for more than a week.
- [ ] I see exactly what will be sent, and to whom, before it goes.
- [ ] Invited players get Google's email, and their replies show in Shelf.
- [ ] I can change the time, add a guest or cancel, and choose whether to tell people.
- [ ] Trying again after a failure never creates a second event.
- [ ] The player recap can be included once the assistant's slice 5 exists. Until then, I can type one.
- [ ] Tokens are never in `shelf.db`, `localStorage` or logs.

### 3. HTML email

*Blocked by: 2.*

- [ ] Gmail permission is asked for only when I turn this on.
- [ ] The email reads well in Gmail and Apple Mail, in light and dark, and as plain text.
- [ ] If some copies fail, I can resend to only those people.

## Testing

| What | How |
|---|---|
| Event and email contents, escaping, time zones and clock changes | `cargo test` on the pure functions |
| Expired access, retries, deleted events and partly failed sends | A small local server standing in for Google |
| Players, times and replies | `cargo test` against a temporary database |
| Layout, including a long guest list and very long names | Stories in both themes |
| Real delivery | By hand, with your own second address, before inviting anyone else |

## Not included

- Finding a time everyone can make. A poll is a different feature.
- Repeating events. Each session gets its own invitation.
- Outlook, iCloud or a shared sign-in for other people's copies of Shelf. That would need Google's review.
- Reading your inbox, or reminders beyond Google's own.

## Still to check

Google's developer pages couldn't be opened while writing this, so these facts came from search results. Confirm them before slice 2:

1. That Personal mode allows both permissions. They may be labelled "sensitive", which matters for reviewed apps but shouldn't here.
2. Whether an event's description keeps HTML formatting in the invitation email. If not, the recap goes in as plain text.
3. Whether guests can see each other's addresses, and whether you want that.
