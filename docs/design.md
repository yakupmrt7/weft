# Design notes

Working notes on design decisions, kept as the project evolves.

## Open questions

- Task allocation: one allocation per task (header + future + output) vs. separate boxes.
- Waker representation: `Arc`-based vs. hand-rolled refcount in the task header.
- Reactor wakeups: `eventfd` vs. a self-pipe for waking a blocked `epoll_wait`.
- Timer structure: binary heap first; hierarchical timing wheel if profiling demands it.
