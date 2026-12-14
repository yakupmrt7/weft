//! # weft-runtime
//!
//! An async runtime written from scratch on top of `std`.
//!
//! Planned components (see the roadmap in the repository README):
//!
//! - [`task`]: task header, raw waker vtable, `JoinHandle`
//! - [`executor`]: single-threaded executor and `block_on`
//! - [`scheduler`]: multi-threaded work-stealing scheduler (Chase-Lev deque)
//! - [`reactor`]: epoll-based I/O readiness driver
//! - [`time`]: timers and `sleep`
//! - [`sync`]: mutex, semaphore, oneshot and mpsc channels
//! - [`net`]: non-blocking `TcpListener` / `TcpStream`

pub mod executor;
pub mod net;
pub mod reactor;
pub mod scheduler;
pub mod sync;
pub mod task;
pub mod time;
