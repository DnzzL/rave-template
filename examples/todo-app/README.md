# Todo App Example

A complete full-stack todo application built with RAVE.

## Run

```bash
# Terminal 1: Backend
cd backend
sqlx migrate run
cargo test
cargo run

# Terminal 2: Frontend
cd frontend
npm install
npm run dev
```

Open http://localhost:5173

## API

- `GET /api/todos` - List todos
- `POST /api/todos` - Create todo
- `PUT /api/todos/{id}` - Update todo
- `DELETE /api/todos/{id}` - Delete todo
