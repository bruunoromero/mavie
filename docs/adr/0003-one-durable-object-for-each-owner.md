# One Durable Object for each owner

Mavie opens to people the Host invites. Each owner gets a Durable Object of their own, with their state, alarm and push key, and one more object holds only the list of Invitations. The rules already describe one owner and one alarm, so they stay as they are, and no request can reach another owner's data by a forgotten condition in a query.

An Invitation is tied to the address of a Google account and not to a secret in a link. An iPhone's Home Screen app starts without anything that Safari knew, so a secret from the link would be lost on installing. On the first sign-in, the Invitation is tied to the permanent ID of the Google account, so that a later change of address locks nobody out.

## Considered Options

- **All owners in one object or one database**: makes questions across owners easy, but every read must then name the right owner, and one alarm would have to serve all of them.
- **A link that works once**: the Host wouldn't need to know the address, but the secret would have to survive the installation through the app's start address.

## Consequences

- Nothing can be asked across owners from what is stored. What the Host wants to learn about use comes from analytics, under a random ID for each owner.
- The Host is shown no owner's data in the app, but whoever runs the Cloudflare account could technically reach it. Owners are told so.
- The object from the time of a single owner is erased and not moved, as the owner decided on 2026-12-31.
