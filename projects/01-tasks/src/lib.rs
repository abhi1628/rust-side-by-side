//! Library half of the `tasks` CLI. Keeping the logic here (and only the
//! argument parsing in `main.rs`) makes it easy to test without a terminal.

pub mod date;
pub mod store;
pub mod task;

pub use date::Date;
pub use store::{NewTask, Store, StoreError};
pub use task::{Priority, Task};
