# Voting and leaderboard rules

The public version is the `/rules` page. The rules live in PostgreSQL (`app.set_vote`, `app.vote_changed`, `app.leaderboard`,
`app.archive_weeks`), so every caller gets the same behaviour. `backend/tests/community.rs` tests them.

## Votes

- One vote per verified account per project. Unverified, suspended, owning and collaborating accounts cannot vote.
- A vote can be withdrawn and given again. It keeps the time of the **first** vote (`votes.counted_at`), so voting again
  never moves it into a newer week.
- Accepting an invitation to a project withdraws the new member's vote for it and hides their review.
- Suspending an account stops its votes counting. Lifting the suspension restores them. Votes stay while someone waits for
  verification again after changing their name or student ID.
- Every change is appended to `vote_events`. The API role cannot read or change that table.
- The vote, its event and the project's counter change in one transaction, under a lock on the project's row.

## Ratings

- One rating per verified account per project, one to five stars. A written review is optional and belongs to the same row.
- "Top rated" (`period = 'rated'`) orders by `app.star_score`: the average as if every project started with five 3-star ratings.
  Votes and stars never affect each other.
- Suspending an account takes its stars and reviews out, like its votes. Reinstating it brings them back.

## Badges

- Worked out by `app.badges` from public activity, except Founder, which the main administrator gives (`app.set_founder`, audited), and Administrator, which follows the role.
- Private, unverified and suspended accounts show none and take no place in the rankings.

## Weeks and rankings

- A week runs from Monday 00:00 to the next Monday 00:00 in Asia/Manila. Months follow the same time zone.
- The weekly and monthly boards count votes first given in that period. The all-time board counts all active votes.
- Ratings never affect a leaderboard.
- Only published projects whose owner is verified and not suspended are ranked.
- Ties: more votes, then whoever reached that number first, then the earlier publication, then the project id.
- The API archives finished weeks at startup and every ten minutes. The result is worked out from `vote_events` as of the moment the week closed,
  so a late run gives the same answer. An archived week never changes, and running the job twice does nothing.
- The top 100 are archived. The top three teams get a notification.

## When someone leaves

Deleting an account removes their votes, reviews and registration details. A team project
passes to the contributor who joined first; a project with no other contributor is deleted.

## The verified badge

The check mark beside a name is separate from the confirmed affiliation that voting and publishing need. There are two:

- **First 20 builders:** a dark blue seal with a gold rim. The first 20 members with a confirmed email, in order of registration,
  are invited by notification and email. They claim it once they are on a published project, their own or as an accepted team
  member. It is free and stays, even if the project is taken down later. An unclaimed invitation keeps its place.
- **The usual blue mark:** for now only people with a title, who run UBuild. They take none of the 20 places.
