# Measuring use

What binds changes to the usage events: what the Host learns about how Mavie is used, in Cloudflare's Workers Analytics Engine. How the Host turns it on and asks for it is in `docs/setup.md`.

## What may never be sent

An event is its name, the time that Cloudflare adds, and the owner's random ID. Nothing else, ever:

- No notes, answers, exercises, weights, Routines, set times or other settings, also not "only whether" or "only how many". An event may say that there was an answer, and not which.
- No address, name or ID of a Google account, no name of a Durable Object, no phone, time zone or place.
- So `UsageEvent` (`rules/src/usage.rs`) is an enum without any payload, and must stay one.

A new event must fit what the first screen of the Welcome and the settings say about it (both show `settings.usage_intro`). If it doesn't, change those words, and those of `frontend/public/privacidade.html`, in the same change. Owners who are through the Welcome never see them again there, so ask the Host first.

## The random ID

- It is made for this alone, with the first event, and stored only in the owner's object (`backend/src/usage.rs`). It is erased with it.
- It never goes into a log, an address or an answer to the app. Neither does an event.
- Nothing that shows the Host an address, such as the list of Invitations, may ever show an ID, an event, or anything worked out from them. Otherwise the Host could tell whose they are.
- The Host knows few people, so times alone can give somebody away: somebody who joined right after an Invitation, for example. Nothing in the app may make that easier.

## When

- The rules decide which events follow, as another part of what `handle` returns (`Outcome::usage`). The backend writes them once the state is saved. One that can't be written is lost and only logged ("Usage not measured"): it never fails a request or an alarm, and nothing tries again.
- Nothing is told before the owner leaves the first screen of the Welcome, which says that this is measured. What happened before isn't told later either, but for pushes that the phone still allows.
- The switch is a setting (`Settings::measures_use`), on by default. It stands on the first screen of the Welcome too: turned off there, nothing is ever told, not even `joined`. Off, it stops all events, that of a deleted account too. What happened meanwhile is still remembered in the state (`Usage`), so that none of it follows once the switch is on again. From then on, only what happens next is told. Whoever turned it off on the first screen and on again later therefore has no `joined`, and neither `welcome_finished` nor `pushes_allowed` if those came meanwhile. So count people by any event of theirs, and not by `joined`.
- What is told once must be remembered in the state, or follow from how it changed. Then a repeated request or alarm tells nothing. The one exception is `push_sent`: the backend gives `Event::PushTaken` once for each push, and a repeated alarm finds none to send. It must also change the state, because opening the app writes nothing otherwise (`opened` in `object.rs`).

## How to read them

| Event | It means | How often |
| --- | --- | --- |
| `joined` | A new owner left the first screen of the Welcome. Signing in alone tells nothing | Once |
| `welcome_finished` | The Welcome is over | Once |
| `pushes_allowed` | A phone gets pushes. Another phone, or allowing them again, tells nothing | Once |
| `app_opened` | The app was opened, or come back to | Once a day |
| `push_sent` | The push service took a push for a phone. One that it refused, or that got no answer in time, tells nothing. Nobody knows whether it arrived | Each push |
| `check_in` | A day counts now, by "Já me mexi" or a Workout | Once for each day that counts |
| `bottle` | One more Bottle than there ever were that day | Each Bottle |
| `meals_answered` | The Meal Question has an answer. Another answer tells nothing | Once a day |
| `comeback_shown` | The owner opened Mavie, or did something there, while a Comeback stood on the home. The push of a Comeback alone tells nothing | Once a day |
| `vacation_started` | A Vacation began. Another day back tells nothing | Once a day |
| `account_deleted` | The owner deleted their account. That the Host took an access away is never told (`ErasedBy`): the event would come at the very second of their tap, and so tell them whose ID it is | Once |

- An event says that something happened. Taking it back tells nothing, so a day with a `check_in` may have none in the end. The same day, or the same Bottle, is never told twice.
- A day is Mavie's: it ends at 04:00 in the phone's time zone. An event has only its time and not its day, so queries take a time zone for granted.
- A Workout that ends or is saved after its day tells its `check_in` then, on a later day than the one that counts.
- One use of the app can tell several events at the same moment. Their order means nothing.
- Cloudflare keeps events for three months, and may keep only some of them if there are very many. The ID is the index by which it does that, so counting IDs stays right. To count events, add up `_sample_interval`, never the rows.

In `wrangler dev`, events go nowhere.
