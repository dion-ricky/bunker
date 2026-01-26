# Bunker

A secure encrypted data storage API built with Rust and Actix-web. Bunker provides a REST API for storing, retrieving, and managing encrypted data with master key-based database access control.

## Features

- **Encryption at Rest**: All data payloads are encrypted using a database key derived from a master key
- **Key Management**: Master key-based unsealing/sealing of the database
- **REST API**: Full CRUD operations on encrypted bunkers
- **SQLite Backend**: Persistent storage with encrypted payloads
- **Hex Encoding**: Encrypted data is hex-encoded for safe transmission

## Prerequisites

- Rust 1.70+
- Cargo

## Building

```bash
cargo build --release
```

## Running

### Initialize Database

Initialize the database with a generated salt:

```bash
cargo run -- --init
```

This creates the database schema and generates a master salt stored in the database.

### Start Server

Run the API server on port 9898 (default):

```bash
cargo run -- --serve
```

Or specify a custom port:

```bash
cargo run -- --serve --port 8080
```

## API Endpoints

### Authentication
The database must be unsealed with the master key before accessing bunker operations.

#### Unseal Database
```
POST /api/unseal
Content-Type: application/json

{
  "master_key": "your_master_key"
}
```

#### Seal Database
```
POST /api/seal
```

### Bunker Operations

#### List All Bunkers
```
GET /api/bunkers
```

#### Get Bunker (Encrypted)
```
GET /api/bunkers/{id}
```

#### Get Bunker (Decrypted)
```
GET /api/bunkers/{id}/decrypted
```

Requires the database to be unsealed.

#### Create Bunker
```
POST /api/bunkers
Content-Type: application/json

{
  "payload": "sensitive data to encrypt"
}
```

Requires the database to be unsealed.

#### Update Bunker
```
PUT /api/bunkers/{id}
Content-Type: application/json

{
  "payload": "updated sensitive data"
}
```

Requires the database to be unsealed.

#### Delete Bunker
```
DELETE /api/bunkers/{id}
```

## Security

- Payloads are encrypted using a key derived from the master key and a salt
- Each encrypted payload includes a nonce for additional security
- Decryption is only possible when the database is unsealed with the correct master key
- The master salt is stored in the database but the master key is never persisted

## Project Structure

```
src/
├── main.rs       - CLI entry point and server initialization
├── api.rs        - REST API endpoints
├── context.rs    - Application context (database key storage)
├── crypto.rs     - Encryption/decryption operations
├── db.rs         - Database operations and queries
└── spec.rs       - Data structure definitions
```

## Example Workflow

```bash
# Initialize database
cargo run -- --init

# Start server
cargo run -- --serve

# In another terminal, unseal the database
curl -X POST http://localhost:9898/api/unseal \
  -H "Content-Type: application/json" \
  -d '{"master_key": "my-secret-key"}'

# Create a bunker
curl -X POST http://localhost:9898/api/bunkers \
  -H "Content-Type: application/json" \
  -d '{"payload": "secret information"}'

# Get encrypted bunker
curl http://localhost:9898/api/bunkers/1

# Get decrypted bunker
curl http://localhost:9898/api/bunkers/1/decrypted

# Seal the database
curl -X POST http://localhost:9898/api/seal
```
