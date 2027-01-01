-- Plan 1, Task 2 (Issue #9): the first schema. PRD-001 FR-2.
-- Times are timestamptz (stored in UTC, shown in America/New_York by the app).
-- Prices are whole cents. A missing price is 'unknown', never 'free'.
-- Accounts, visits and favorites come in plan 3; duplicate_link comes in Task 5.

create extension if not exists postgis;

-- One row per source. Only sources whose terms_status is 'ok' are collected.
create table source (
    id               text primary key,
    name             text not null,
    base_url         text not null,
    terms_status     text not null check (terms_status in ('ok', 'needs_permission', 'off')),
    attribution_text text not null default '',
    schedule         text,
    last_run_at      timestamptz
);

-- Places. Plain latitude and longitude until a task needs distance queries.
create table venue (
    id             uuid primary key default gen_random_uuid(),
    name           text not null,
    address        text,
    lat            double precision,
    lng            double precision,
    indoor_outdoor text not null default 'unknown'
                   check (indoor_outdoor in ('indoor', 'outdoor', 'both', 'unknown')),
    kind           text not null default 'venue' check (kind in ('park', 'restaurant', 'venue')),
    status         text not null default 'open' check (status in ('open', 'coming_soon', 'closed')),
    first_seen_at  timestamptz not null default now()
);

-- Raw rows from a scraper run. Apart from the source and its event id, fields may be missing here: the staging checks
-- (Task 3) decide whether a row is promoted, and a failed row keeps its reasons.
create table staging_event (
    id              bigint generated always as identity primary key,
    source_id       text not null references source (id),
    source_event_id text not null,
    source_url      text,
    title           text,
    starts_at       timestamptz,
    ends_at         timestamptz,
    all_day         boolean not null default false,
    venue_name      text,
    venue_address   text,
    lat             double precision,
    lng             double precision,
    price_min       bigint,
    price_max       bigint,
    price_status    text not null default 'unknown' check (price_status in ('free', 'paid', 'unknown')),
    ticket_url      text,
    age_rule        text not null default 'all_ages' check (age_rule in ('all_ages', 'family', 'adults_21')),
    tags            text[] not null default '{}',
    indoor_outdoor  text not null default 'unknown'
                    check (indoor_outdoor in ('indoor', 'outdoor', 'both', 'unknown')),
    status          text not null default 'pending' check (status in ('pending', 'promoted', 'rejected')),
    rejections      jsonb not null default '[]' check (jsonb_typeof(rejections) = 'array'),
    fetched_at      timestamptz not null default now()
);

create index staging_event_pending on staging_event (source_id) where status = 'pending';

-- Live events. Each one links to every source that listed it through event_source.
-- ends_at is always set: a date-only event runs to 23:59 Eastern.
create table event (
    id             uuid primary key default gen_random_uuid(),
    venue_id       uuid references venue (id),
    title          text not null,
    starts_at      timestamptz not null,
    ends_at        timestamptz not null,
    all_day        boolean not null default false,
    price_min      bigint,
    price_max      bigint,
    price_status   text not null default 'unknown' check (price_status in ('free', 'paid', 'unknown')),
    ticket_url     text,
    age_rule       text not null default 'all_ages' check (age_rule in ('all_ages', 'family', 'adults_21')),
    audiences      text[] not null default '{}'
                   check (audiences <@ array['family', 'date_night', 'adults_social']::text[]),
    audience_clue  text,
    trust_score    smallint check (trust_score between 0 and 5),
    trust_reasons  jsonb not null default '[]' check (jsonb_typeof(trust_reasons) = 'array'),
    venue_kind     text check (venue_kind in ('public', 'private_address')),
    tags           text[] not null default '{}',
    indoor_outdoor text not null default 'unknown'
                   check (indoor_outdoor in ('indoor', 'outdoor', 'both', 'unknown')),
    fetched_at     timestamptz not null default now()
);

create index event_starts_at on event (starts_at);

-- Where each live event came from. A source's event is stored once per source;
-- the same source_event_id from another source is a different listing.
create table event_source (
    event_id        uuid not null references event (id) on delete cascade,
    source_id       text not null references source (id),
    source_event_id text not null,
    source_url      text not null check (source_url <> ''),
    fetched_at      timestamptz not null default now(),
    primary key (source_id, source_event_id)
);

create index event_source_event on event_source (event_id);

-- Weather Service forecast, one row per 12-hour period.
create table forecast (
    starts_at   timestamptz primary key,
    ends_at     timestamptz not null,
    is_daytime  boolean not null,
    rain_chance smallint not null check (rain_chance between 0 and 100),
    temp_f      smallint not null,
    summary     text not null,
    fetched_at  timestamptz not null default now(),
    check (ends_at > starts_at)
);
