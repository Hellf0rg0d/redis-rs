# A Simple Rust Redis Program
An async, in-memory key-value store using Rust, Hyper, and Tokio.

**Run the Server:** `cargo run` (starts on `127.0.0.1:3000`)

**API Endpoints:**
* `GET /redis-rs` -> Health check
* `POST /redis-rs/set-key` -> Body: `key=x&value=y` (x-www-form-urlencoded)
* `GET /redis-rs/get-key` -> Body: `key=x` (x-www-form-urlencoded)
* `POST /redis-rs/delete-key` -> Body: `key=x` (x-www-form-urlencoded)
