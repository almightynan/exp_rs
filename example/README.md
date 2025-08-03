# Example: web_rs

This is a working backend example using the `web_rs` crate.

## How to run
1. Make sure you have `web_rs` in your dependencies (or path).
2. Run `cargo build` && `cargo run` to start the backend

## Features
- Logging middleware
- GET `/` route (shows query params)
- POST `/echo` route (echoes JSON)
- GET `/static` route (serves a static file)

## Example requests
```bash
curl "http://127.0.0.1:3000/?foo=bar"
curl -X POST -H "Content-Type: application/json" -d '{"msg":"hello"}' http://127.0.0.1:3000/echo
```
