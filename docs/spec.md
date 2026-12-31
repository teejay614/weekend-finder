# Columbus weekend finder spec

Approved by the customer on 2026-12-30.

## Goals and audience

A personal feed that answers one question each week: what should our family do around Columbus this weekend? It is for one household, whoever is in it as life changes, not the public.

- **Weekend feed:** picks for today, this weekend and next weekend, so events show up early enough to plan.
- **Weather-aware:** a sunny Saturday brings parks and outdoor events; rain brings indoor picks.
- **Free and paid:** free park programs sit beside ticketed shows and games, each with its price.
- **Date night:** new restaurant openings, with a one-line reason for each pick.
- **Been there and favorites:** each adult signs in, marks places done, rates them and saves favorites. A favorite that has ended shows in red with the label Ended.
- **Fully automatic:** no manual event entry. Data comes from open, government or permitted sources.

The build also shows off an AI QA loop: a validator agent that checks the data and the feed against this spec.

**Repo:** the code lives in a public repo on your personal GitHub as a showcase. Household data never goes in it: accounts, home area, been-there history, favorites, ratings and API keys live only in the hosted database and secrets. The repo ships with a made-up sample household and recorded source data for tests and demos.

## Sources

Eight sources are safe to start with for a personal app. Downtown Columbus is out unless it gives written permission, and Reddit needs an approved application first. Terms were read on each site on Dec 30, 2026, unless marked otherwise.

| Source | Gives the feed | Terms for automated collection | How the app uses it |
|---|---|---|---|
| [Columbus Public Health food layer](https://maps2.columbus.gov/arcgis/rest/services/Schemas/Health/MapServer/3) | New restaurant permits (date night) | Public city data service. No license text found, and the city’s disclaimer page could not be read | Daily query; store name, address, type, permit date; credit “City of Columbus” |
| [City plan review PDFs](https://www.columbus.gov/Services/Food-Protection-Program) | Restaurants coming soon | Same city site, same open question on license | Monthly; AI pulls name and address only |
| [Ticketmaster Discovery API](https://developer.ticketmaster.com/support/terms-of-use/) | Paid concerts, games, shows | Free key, 5,000 calls a day; cache only for reasonable periods; no revenue | Twice a day; keep event facts and ticket link; refresh before showing |
| [National Weather Service API](https://www.weather.gov/documentation/services-web-API) | 7-day forecast | Free, open data for any purpose; a User-Agent with contact is required | Every 3 hours; cache per response headers |
| [Columbus Rec and Parks](https://columbusrecparks.com/wp-json/tribe/events/v1/events) | Free family programs | City site with no terms page; robots.txt allows all; content is copyrighted | Daily, slow; store facts and link only, no photos or full text |
| [Metro Parks](https://www.metroparks.net/wp-json/tribe/events/v1/events) | Hikes, nature programs | No terms of use on its [policy page](https://www.metroparks.net/about-us/policy-page/); robots.txt blocks calendar downloads, not this feed | Daily, slow; this feed only, never the program booking site, which turns bots away |
| [Columbus Zoo events](https://www.columbuszoo.org/events) | Family and 21+ events | No website terms on its [policies](https://www.columbuszoo.org/policies) or privacy pages; robots.txt allows /events | Weekly, slow page read; facts, tags and link |
| Free local news feeds | Headlines for “in the news” | [NBC4](https://www.nbc4i.com/feed/), ThisWeek and Columbus Messenger feeds listed by [Feedspot](https://rss.feedspot.com/columbus_ohio_news_rss_feeds); each site’s terms not yet read | Headline, date and link only |
| [Downtown Columbus](https://downtowncolumbus.com/terms-of-use/) | Date-night events downtown | Terms ban robots and automated data gathering | Not collected. Ask Downtown Columbus Inc. for permission, or link to its calendar |
| Reddit (r/Columbus) | Local tips and weekend threads | Official terms could not be opened here. Second-hand guides say free access is only for approved non-commercial use, with OAuth and 100 queries a minute | Later, only after an approved application |
| Columbus Dispatch | News | Site could not be opened here; no official free feed confirmed | Not collected; no paywall workarounds |
| Columbus Metropolitan Library | Kids’ programs | Event pages offer Add to Calendar; no feed address found | Open question |

**Structured event tags:** many venue sites publish schema.org Event tags (name, start, place, offers) for search engines. Where a site’s terms and robots rules allow it, the scraper reads those tags first, because they are cleaner and lighter than reading the page.

**Social media and pasted links:** the app does not scrape Facebook, Instagram or X. X’s developer rules ban scraping outside its API, and Meta’s rules ban automated collection without permission. Instead, a household member can paste a link to a post or event page they found. The scraper agent reads that one page, fills in a draft event, and runs it through the same staging and trust checks as everything else.

Every card links back to the original page, and the app keeps short facts, not copied descriptions or photos.

## The feed

The home screen is one scrolling feed in three views: Today, This weekend, and Next weekend. Next weekend exists so an event like a store’s New Year’s Eve party shows up a week or more ahead, not the day of.

**Every card shows:** title, date and time in Eastern time, place, price (Free, a price range, or Unknown), who it suits, its confidence level, a one-line reason for the pick, the source’s name, and a link to the original listing.

**Sections in the feed:**

- **Get outside:** parks, hikes and outdoor events, shown only when the forecast for that day and time is good.
- **Family events:** free and paid events tagged for kids.
- **Date night:** restaurants first seen in the last 90 days, plus couples’ outings. The reason names what is new, like “opened this month on N High St”.
- **Your favorites:** saved places and events, with a note when a saved venue has a new event.
- **In the news:** a few local headlines with links.
- **Adults and singles:** 21+ events, mixers, trivia, comedy, concerts and nightlife.
- **Big day trip:** a few standout places 45 minutes or more away.

**Pick rules (scored, highest first):**

1. Drop anything that has ended, is outside the view’s dates, or is 21+ in a family section.
2. Weather: “good” means a daytime chance of rain under 30% and a high from 45 to 90 °F. Outdoor items need good weather in their time slot; otherwise they drop to the bottom with a rain note.
3. Day: Saturday and Sunday favor all-day outings; weekday evenings favor short events and dinners.
4. Price: every card shows its price; the Free chip narrows one visit to free events.
5. History: places marked done in the last 60 days rank lower. Places rated 4 or 5 come back after 60 days.
6. Favorites: a new event at a saved venue gets a boost and a “New at a favorite” label.

**Drive tiers:** drive time is measured from the household’s home area, which is stored only in the database.

- **Close by (up to 15 minutes):** quick outings and weeknight picks.
- **Around town (up to 30 minutes):** the normal weekend range.
- **Big day trip (45 minutes and up):** a separate section for standout places worth a full day, like a large museum in Dayton. It shows a few picks a week, not everything that far out.

**Weekly nudges:** the feed is always in the app. Each person can also opt in to a Thursday phone alert with the top 3 weekend picks (Web Push from the home-screen web app on iPhone or Android) and a Friday morning email with the weekend feed and links. Both are off until that person turns them on, and the scheduler sends only to people who opted in.

**Who**** it’s for, with nothing hidden:** the app asks for no topics or interests at sign-up and never narrows the feed to what one person has liked, because a household’s life changes: single, married, kids. Every event is tagged with who it suits, and the feed always shows every group in its own section.

- **Family:** kid-friendly picks that work across ages rank first, and each card carries an age note, like “Best for 5 and up”.
- **Date night:** new restaurants and couples’ outings.
- **Adults and singles:** 21+ events, mixers, trivia nights, comedy, concerts and nightlife.

On-screen chips (Family, Date night, Adults and singles, Free) narrow the view for one visit and reset the next time the app opens. Nothing about what a person likes is saved as a filter. Been-there history only keeps a place from repeating too soon.

The scraper agent tags each event with its audiences from the source’s own tags (like a Family Event or 21+ label), the venue kind, the time of day and the title, and records which clue it used. Staging rejects an event tagged both Family and 21+. Events with no clear audience show in every section with an “audience unknown” note, never into Family by default.

**Accounts:** each adult in the household signs in with an email link or a passkey. Been-there history and ratings belong to one person. Favorites can be personal or shared with the household.

**Expired favorites:** a saved event is Ended once its end time passes (or its start time plus 3 hours when no end is given). A saved place is Ended when a source marks it closed. Ended favorites show in red with the word Ended, so the meaning never rests on colour alone.

## Trust and warnings

Every event gets a trust score from checks the app can actually run, and cards that fall short say exactly what couldn’t be confirmed. The app never calls an event safe.

**Is the listing real?**

- The venue address maps to a real place.
- A second source lists the same event.
- Tickets are sold on a known ticket site, or the event is free from a known organizer.
- The organizer has run past events the app has seen.
- The date, price and place match across sources.

**Facts about a real event:** public venue or private home address; daytime or late night; 21+ or all ages; ticketed entry or open door.

**Confidence level:** every card shows how sure the app is that the listing is accurate, from the five checks above.

- **High (4 or 5 checks pass):** shown as “Confidence: High”.
- **Medium (2 or 3 pass):** shown as “Confidence: Medium”, with the checks that failed.
- **Low (0 or 1 pass):** shown as Unverified with its reason, like “Address not found” or “Only one post lists this”.

Event facts show as plain labels, like “Private address” or “Ends after midnight”. Confidence is about whether the listing is accurate, never a promise that an event is safe. Pasted links start at Low until checks pass. Only High events go in the Thursday alert or the Friday email.

## Data model

Seven tables hold the live data; staging copies of `venue` and `event` hold raw rows until they pass the checks. Times are stored in UTC and shown in America/New_York.

| Table | Key fields | Notes |
|---|---|---|
| source | id, name, base_url, terms_status, attribution_text, schedule, last_run_at | One row per source; terms_status is ok, needs_permission or off |
| venue | id, name, address, lat, lng, indoor_outdoor, kind (park, restaurant, venue), status (open, coming_soon, closed), first_seen_at | Restaurants enter from the food permit layer; first_seen_at drives Date night |
| event | id, source_id, source_event_id, source_url, venue_id, title, starts_at, ends_at, price_min, price_max, price_status (free, paid, unknown), ticket_url, age_rule (all_ages, family, adults_21), audiences (family, date_night, adults_social), audience_clue, trust_score, trust_reasons, venue_kind (public, private_address), tags, indoor_outdoor, fetched_at | Unique on (source_id, source_event_id); source name and URL are required for every card |
| forecast | date, period (morning, afternoon, evening), rain_chance, high_f, low_f, summary, fetched_at | From the Weather Service, one row per 12-hour period |
| household_user | id, email, display_name, alert_opt_in, email_opt_in, created_at | A few people per household |
| visit | id, user_id, venue_id or event_id, visited_on, rating (1 to 5, optional) | The “been there” history; private to its user |
| favorite | id, user_id, venue_id or event_id, shared (true or false), created_at | Shared favorites show for the whole household |

A `duplicate_link` table records when two staging rows were judged the same event across sources, so the merge can be checked later.

## Staging checks

Every scraper run writes to staging. A row reaches the live tables only if it passes all of these; a failed row stays in staging with its reason.

1. **Schema:** required fields present (title, starts_at, source_id, source_url); types and enums valid.
2. **Source allowed:** the source’s terms_status is ok.
3. **Time sanity:** starts_at parses with a time zone, ends_at is after starts_at, and the event is not already over.
4. **Duplicates:** same title (fuzzy match), same venue and start within 30 minutes counts as one event, from one source or several. The kept row lists every source.
5. **Price:** price_min is not more than price_max; a free tag with a price above 0 fails; a missing price becomes Unknown, never Free.
6. **Age:** an adults_21 event cannot carry a family or kids tag.
7. **Links:** source_url and ticket_url are https and answer with a success code on a slow check.
8. **Place:** the venue geocodes inside Franklin County or the next ring of counties.

## API endpoints

A REST API described by an OpenAPI 3.1 file in the repo; the validator reads that file as its contract. All routes but sign-in need a session.

| Method and path | Does |
|---|---|
| POST /auth/login, POST /auth/logout | Email link or passkey sign-in for household members |
| GET /feed?view=today|weekend|next_weekend | Scored cards for the view, with reason, source and link |
| GET /events, GET /events/{id} | Search and read events (date range, price, tags, indoor or outdoor) |
| GET /venues, GET /venues/{id} | Search and read places |
| GET /forecast?date= | Forecast periods used by the feed |
| GET, POST, DELETE /me/visits | The signed-in user’s been-there history and ratings |
| GET, POST, DELETE /me/favorites | Favorites, each with an ended flag |
| GET /sources | Source list with terms status and attribution text |
| POST, PATCH, DELETE /admin/events, /admin/venues | Corrections by the developer only; never public writes |
| GET /admin/staging | Rows held in staging and why |

## Agent loop

Three agents and the staging checks keep the data clean, and the validator never sees the developer’s reasoning, only this spec, the OpenAPI file and the data.



1. **Scraper agent** runs each source on its schedule and writes only to staging.
2. **Staging checks** promote clean rows to the live tables.
3. **Validator agent** samples the live API and feed each night and after each deploy. A data issue goes back to that source’s config; a code bug becomes a GitHub Issue with the request, response and the spec rule it breaks.
4. **Developer agent** (you plus Claude) fixes the bug behind a GitHub Actions test gate. Every confirmed finding becomes a regression test.

## Validator eval cases

Each case plants one bug in a copy of the app or its data, runs the validator, and checks that it files the right finding. The first eval set has 21 cases; the bar is all 21 caught, no more than 1 false alarm on a clean run, and every test passing after the fixes.

| # | Planted bug | Validator should report | Kind |
|---|---|---|---|
| 1 | The same concert from Ticketmaster and a venue feed shows twice | Duplicate across sources | Data |
| 2 | An event that ended yesterday is in This weekend | Past event in the feed | Code |
| 3 | A 7 PM Eastern start stored without a zone shows as 2 PM | Time zone shift of 5 hours | Code |
| 4 | A ticket link returns 404 | Broken ticket link | Data |
| 5 | A $25 event is labeled Free | Price does not match source | Data |
| 6 | A 21+ zoo event carries a family tag | Adults-only event in a family section | Data |
| 7 | Saturday forecast is 80% rain, yet a park hike leads Get outside | Outdoor pick on a rainy day | Code |
| 8 | A store’s New Year’s Eve event is in the data 10 days ahead but missing from Next weekend | Upcoming event not surfaced in time | Code |
| 9 | A saved event ended last night and its favorite is not marked Ended | Expired favorite not flagged | Code |
| 10 | A live favorite shows red and Ended | Live favorite wrongly flagged | Code |
| 11 | User A’s been-there history appears in user B’s feed or /me/visits | History leaks between users | Code |
| 12 | A place visited last week is the top Date night pick | Recent visit not ranked down | Code |
| 13 | A card has no source name or link | Missing source on a card | Code |
| 14 | A restaurant first seen 2 years ago shows as new for Date night | Stale opening labeled new | Data |
| 15 | A bar crawl is tagged Family because its venue is a park | Wrong audience tag | Data |
| 16 | With no chip tapped, the feed leaves out the Adults and singles section | A group hidden without the user asking | Code |
| 17 | A pasted event whose address maps to nothing shows no warning | Unverified label missing | Code |
| 18 | A Ticketmaster concert also listed by its venue shows Unverified | Verified event wrongly flagged | Code |
| 19 | An event at a private home address shows no Private address label | Event fact missing | Data |
| 20 | An Unverified event appears in the Thursday alert | Unverified event in a nudge | Code |
| 21 | An event that passes 1 of 5 checks shows Confidence: High | Confidence level doesn’t match its checks | Code |

The validator records, per run: catch rate, false alarms, and time to file. Each case is kept as a regression test once its fix lands.

## Approaches considered

| Approach | Trade-off | Status |
|---|---|---|
| Python for the API and agents, Next.js web app | Fastest to build, with the most agent tooling | First draft; replaced |
| Rust for the API and scraper, Next.js web app, hosted QA agent | Compiler catches agent mistakes early; a hobby language to learn; fewer agent tools in Rust | Chosen by you, Dec 30 |
| Native iPhone app | Feels native, but needs App Store review and a Mac to build | Deferred to the backlog |

**Calls left to the builder, marked as mine:** the weather thresholds (rain under 30%, 45 to 90 °F), the 60-day repeat window, the 90-day new-restaurant window, the confidence cut-offs, the duplicate match rule (fuzzy title, same venue, start within 30 minutes), and which ticket sites and organizers count as known. Each can be tuned without changing the design.

## Tech stack

Proposed: Rust runs the API, the scraper and the agent tools; the phone-friendly front end is TypeScript. Agents write most of the Rust code, and you own the test strategy, the evals and the reviews. Rust’s compiler acts as a strict first reviewer of agent-written code. Library versions get checked when the repo is set up.

| Layer | Pick | Why |
|---|---|---|
| Front end | Next.js (React, TypeScript) as an installable web app | Installs to the home screen on iPhone and Android with no app store review; one codebase for phones and PC |
| API | Rust with Axum; utoipa writes the OpenAPI file from the code | The validator’s contract can’t drift from the API |
| Database | Postgres with PostGIS, queried through sqlx | Queries are checked against the schema at compile time; distance from home and map queries; row-level security keeps each user’s history private |
| Sign-in | Supabase Auth (email link, passkeys), tokens checked in Axum | No passwords to store; user ids feed row-level security |
| Scheduler | GitHub Actions on a cron | Free, logs every run, and the same place the test gate lives |
| Scraper agent | A Rust program: reqwest for feeds and APIs, the scraper crate for HTML, one config file per source; the official Anthropic Rust SDK (beta) for messy pages and PDFs | Plain code parses what it can; the model reads only what code can’t |
| Validator agent | Claude Managed Agents (beta): Anthropic hosts the loop and its sandbox; it gets only the spec, the OpenAPI file, a read-only database login and the API | Kept apart from the developer agent by design, so its findings are independent; billed per session on top of tokens |
| Developer agent | Claude Code working on GitHub Issues, opening pull requests you review | Every change is a reviewable PR behind the test gate |
| Hosting | Vercel for the front end, Fly.io for the Rust API, Supabase for Postgres | Small hobby tiers; each deploys from GitHub |

**Code to learn from:** City Scrapers (MIT) is built for Chicago public meetings, so the app borrows only its pattern: one scraper per source, a shared event format and daily scraper tests, rebuilt for Columbus. mapsee-aggregator (MIT) handles calendars, open data, Ticketmaster and duplicates, but it is new with one maintainer, so it is a candidate to evaluate, not a dependency. AGPL projects such as Gancio and Firecrawl are left out, so the repo stays simple to license.

## Test stack

Each layer of the test stack checks one of the things the validator can’t: the code, the contract, the screens, the data and the agents themselves.

| Layer | Tool | What it covers |
|---|---|---|
| Unit | cargo test (Rust), Vitest (front end) | Pick rules, weather thresholds, expiry rule, duplicate matching, audience tags |
| Scraper | cargo test with saved pages served by wiremock | Each source’s parser against recorded responses, so tests never hit the live sites |
| Integration | cargo test against Postgres in Docker (testcontainers), with fake source fixtures | Staging checks, promotion to live tables, and the API on a real database |
| API contract | Schemathesis on the OpenAPI file | Generated requests find responses that break the spec |
| Privacy | Integration tests with two test users | One user can never read or change another’s visits or private favorites |
| End to end | Playwright (TypeScript) | Sign in, see the weekend feed, favorite an event, watch it turn Ended, with Playwright’s device profiles (an iPhone on WebKit, an Android phone on Chromium, and desktop), run in GitHub Actions so no Mac is needed; home-screen install and push opt-in checked by hand on your own iPhone before each release; a paid real-device cloud like BrowserStack is a later option |
| Data checks | Rust validation in staging plus SQL checks | The staging checks above, as tests that fail the run |
| Agent evals | A cargo test harness that plants each eval bug, runs the validator and scores it | Catch rate, false alarms and time to file, saved per run |
| CI gate | GitHub Actions | Format and lint (rustfmt, clippy, ESLint), types (tsc), unit, scraper, integration, contract, privacy and end-to-end tests on every PR; agent evals nightly and on any PR that touches the validator |

End-to-end tests don’t care what language the server is in: Playwright drives the real app in a browser, so the Rust choice changes only the unit and integration layers. Detox is for native React Native apps, so it doesn’t apply here.

## Agents in Slack (later phase)

After the core feed works, each agent posts to your hobby Slack channel as its own bot, so you can watch them work and steer them from your phone.

- **Scraper bot:** a run report after each scheduled run, like “Found 42 events this week; Metro Parks page changed”.
- **QA bot:** nightly results and each finding, with a link to the GitHub Issue it filed.
- **Developer bot:** a note when a fix’s pull request is ready for your review.
- **You:** reply in the thread with “rerun” to repeat a check, or “approve” to let the developer agent start a fix. Approving never merges code; merging stays your step in GitHub.

The bots only post run results and links. No household data, history or favorites ever goes to Slack.

## Hosting decision (open)

I suggest Vercel for the front end, one small always-on Fly.io machine for the Rust API and the Slack bot, and GitHub Actions for the scheduled agent runs. Prices were read on each site’s own pages on Dec 30, 2026.

| Option | Rust API and Slack bot | Scheduled agent runs | Free tier and cost |
|---|---|---|---|
| [Vercel](https://vercel.com/docs/functions/runtimes/rust) | Rust runtime is in beta; runs as short request-response functions, fine for Slack’s event webhooks | Not suited to scrapers that run for minutes | Best fit for the Next.js front end |
| [Fly.io](https://fly.io/pricing/) | Any Docker container, always on; Slack can reach it any time | No cron listed on its pricing page; use GitHub Actions | Free plan includes $5 of usage a month; smallest always-on machine $2.19 a month in Ashburn |
| [Render](https://render.com/pricing) | Rust and Docker supported | Cron jobs billed by the minute, from $0.00016 a minute | Free instances have usage limits; cheapest paid service $7 a month |
| [Railway](https://docs.railway.com/pricing/plans) | Docker apps | Not listed on its plans page | Free plan has $5 of usage and apps sleep when idle; Hobby $5 a month |
| [Shuttle](https://docs.shuttle.dev/pricing/overview) | Built for Rust | Not checked | Plans start at Pro; no free tier listed |

GitHub Actions runs the scraper and the nightly QA run on a cron for free, so only the API and the Slack bot need an always-on host.

## Backlog for GitHub

The open blockers, written as issues ready to file once the repo exists. None are filed yet.

| Title | Type | Context | Done when | Labels |
|---|---|---|---|---|
| Get permission to read Downtown Columbus events | Enhancement | Its terms ban robots and automated gathering, so the source is off | Written permission is saved in the repo docs and the source’s terms_status is set to ok, or the source is closed as declined | source, terms, blocked-external |
| Add r/Columbus as a source after Reddit API approval | Enhancement | Reddit’s free access needs an approved non-commercial application; its official terms were not read yet | Terms read, app approved, OAuth client set up, weekend threads parsed into cards within 100 queries a minute | source, terms, blocked-external |
| Replace the Dispatch with free local news | Enhancement | No official free Dispatch feed was found, and the app will not get around its paywall | At least two free feeds with terms read show headline, date and link in In the news | source, news |
| Find the library’s events feed | Enhancement | Event pages offer Add to Calendar, but no feed address was found | A feed or calendar URL is confirmed, terms read, and kids’ programs show in Family events | source, family |
| Get Metro Parks program details without its booking site | Enhancement | Its program booking site turns bots away under its robots rules, so only the events feed is read | Program fields the family needs (age, registration needed) come from the feed or from Metro Parks by permission | source, family, blocked-external |
| Confirm the City of Columbus open data license | Issue | The city’s disclaimer page could not be read; the food permit data runs without a known license | License text is linked in the sources table with the attribution it asks for | terms, data |
| Read the terms of NBC4, ThisWeek and Columbus Messenger feeds | Issue | Listed by a feed directory, not checked on each site | Each feed is marked ok or off in the sources table, with a link to its terms | terms, news |
| Native iPhone app | Enhancement | Version 1 is a web app added to the home screen; a native app needs App Store review | A decision on SwiftUI or React Native, the same API and tests, and an App Store submission plan | client, later |
| Choose hosting for the Rust API and Slack bot | Decision | Hosting comparison above; suggestion is Fly.io plus GitHub Actions | A host is picked, a hello-world Rust API is deployed, and monthly cost is written down | infra, decision |
| Agents post to the hobby Slack channel | Enhancement | Each agent reports as its own bot; thread replies rerun checks or approve a fix | Three bots post run reports, a “rerun” reply repeats a check, and no household data reaches Slack | agents, slack, later |

Every confirmed validator finding is filed the same way, as an issue with its evidence and the regression test that closes it.

## Pages checked

Pages read on Dec 30, 2026:

- [Downtown Columbus terms of use](https://downtowncolumbus.com/terms-of-use/)
- [Metro Parks policy page](https://www.metroparks.net/about-us/policy-page/)
- [Columbus Zoo policies](https://www.columbuszoo.org/policies) and [privacy policy](https://www.columbuszoo.org/privacy-policy)
- [City of Columbus site privacy policy](https://columbus.gov/Privacy) and [GIS page](https://www.columbus.gov/gis)
- [National Weather Service API documentation](https://www.weather.gov/documentation/services-web-API)
- [Reddit API pricing summary (second-hand)](https://www.painpointmap.com/blog/reddit-api-pricing)
- [Feedspot list of Columbus news feeds](https://rss.feedspot.com/columbus_ohio_news_rss_feeds)
- Earlier checks from the data sources task: [Ticketmaster terms](https://developer.ticketmaster.com/support/terms-of-use/), [food permit layer](https://maps2.columbus.gov/arcgis/rest/services/Schemas/Health/MapServer/3)

