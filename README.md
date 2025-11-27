# {{ project_name }}

Minimal x402 payment API using Axum and Rust.

## Overview

This is a basic starter template for building payment-enabled APIs with x402. It demonstrates:

- ✅ Axum HTTP server setup
- ✅ Health check endpoint
- ✅ Basic request/response handling
- ✅ Environment configuration
- ✅ Structured logging with tracing
- ✅ Ready for x402 payment integration

## Quick Start

### Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Cargo (comes with Rust)

### Running the Server

1. **Clone/create the project**
   ```bash
   cd {{ project_name }}
   ```

2. **Set up environment**
   ```bash
   cp .env.example .env
   ```

3. **Run the server**
   ```bash
   cargo run
   ```

   The server will start on `http://localhost:{{ port }}`

4. **Test the server**

   **Health check:**
   ```bash
   curl http://localhost:{{ port }}/health
   ```

   **Response:**
   ```json
   {
     "status": "healthy",
     "service": "x402-payment-api",
     "version": "0.1.0"
   }
   ```

   **Test endpoint:**
   ```bash
   curl -X POST http://localhost:{{ port }}/test \
     -H "Content-Type: application/json" \
     -d '{"message": "Hello, world!"}'
   ```

## Project Structure

```
{{ project_name }}/
├── src/
│   └── main.rs           # Main application
├── Cargo.toml            # Dependencies
├── .env.example          # Environment template
├── .gitignore            # Git ignore rules
└── README.md             # This file
```

## Endpoints

### `GET /health`

Health check endpoint. Always returns 200 OK.

**Response:**
```json
{
  "status": "healthy",
  "service": "x402-payment-api",
  "version": "0.1.0"
}
```

### `POST /process`

Main payment processing endpoint. Currently a placeholder.

**Request:**
```json
{
  "message": "Your request"
}
```

**Response:**
```json
{
  "success": true,
  "message": "Payment processed successfully",
  "request_id": "uuid"
}
```

### `POST /test`

Simple test endpoint (no payment required).

**Request:**
```json
{
  "message": "Your message"
}
```

**Response:**
```json
{
  "success": true,
  "echo": "Your message",
  "timestamp": "2024-01-01T12:00:00+00:00"
}
```

## Configuration

Edit `.env` to customize:

- `PORT` - HTTP server port (default: {{ port }})
- `RUST_LOG` - Logging level (default: info)

## Development

### Building

```bash
cargo build
```

### Running in debug mode

```bash
cargo run
```

### Running in release mode

```bash
cargo build --release
./target/release/{{ project_name }}
```

### Running tests

```bash
cargo test
```

### Code formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

## Adding x402 Payment Support

To add x402 payment validation:

1. Import the `x402` crate (already in dependencies)

2. Update the `/process` endpoint to:
   - Accept x402 payment payloads
   - Validate payment signatures
   - Verify with the x402 facilitator
   - Settle the payment

3. Example (simplified):
   ```rust
   async fn process_payment(
       Json(payload): Json<PaymentRequest>
   ) -> impl IntoResponse {
       // Validate x402 payment
       // Process business logic
       // Settle payment
       // Return response
   }
   ```

## Deployment

### Docker

Create a `Dockerfile`:

```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates
COPY --from=builder /app/target/release/{{ project_name }} /usr/local/bin/
EXPOSE {{ port }}
CMD ["{{ project_name }}"]
```

Build and run:
```bash
docker build -t {{ project_name }} .
docker run -p {{ port }}:{{ port }} {{ project_name }}
```

### Cloud Deployment

This template is ready for deployment on:
- Heroku
- Railway
- Replit
- DigitalOcean
- AWS (Lambda, EC2, ECS)
- Google Cloud (Cloud Run)

Set the `PORT` environment variable to match your platform's requirements.

## Next Steps

1. Replace the placeholder endpoints with your business logic
2. Add database integration (PostgreSQL recommended)
3. Implement x402 payment validation in `/process`
4. Add comprehensive error handling
5. Deploy to production

## Troubleshooting

### "Port already in use"
```bash
# Change PORT in .env or use a different port:
PORT=3001 cargo run
```

### "Binding to 0.0.0.0:3000"
This is normal. The server is listening on all network interfaces.

### Build failures
Ensure you have Rust 1.70+:
```bash
rustup update
rustc --version
```

## Resources

- [Axum Documentation](https://docs.rs/axum/)
- [x402 Documentation](https://docs.cdp.coinbase.com/x402/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Tokio Documentation](https://tokio.rs/)

## License

MIT

## Support

For issues or questions:
- Check the [x402 documentation](https://docs.cdp.coinbase.com/x402/)
- Open an issue on GitHub
- Join the community Discord

---

**Created with cargo-x402** 🚀
