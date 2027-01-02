-- Plan 1, Task 5 (Issue #18): a record of every merge, so it can be checked later (spec, Data model).
-- One row each time a staging row joins a live event it didn't make: the event, the live row it
-- matched, and the row that joined. A row joins at most once.

create table duplicate_link (
    id                bigint generated always as identity primary key,
    event_id          uuid not null references event (id) on delete cascade,
    kept_staging_id   bigint not null references staging_event (id),
    joined_staging_id bigint not null unique references staging_event (id),
    linked_at         timestamptz not null default now(),
    check (kept_staging_id <> joined_staging_id)
);

create index duplicate_link_event on duplicate_link (event_id);
