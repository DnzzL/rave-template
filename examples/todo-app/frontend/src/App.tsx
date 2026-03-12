import { useState, useEffect } from 'react';

interface Todo {
  id: number;
  title: string;
  completed: boolean;
  created_at: string;
}

interface ApiResponse<T> {
  success: boolean;
  data?: T;
  message?: string;
}

async function api<T>(endpoint: string, options?: RequestInit): Promise<ApiResponse<T>> {
  const res = await fetch(endpoint, {
    ...options,
    headers: { 'Content-Type': 'application/json', ...options?.headers },
  });
  return res.json();
}

function App() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [title, setTitle] = useState('');

  useEffect(() => {
    loadTodos();
  }, []);

  async function loadTodos() {
    const res = await api<Todo[]>('/api/todos');
    if (res.success && res.data) setTodos(res.data);
  }

  async function addTodo(e: React.FormEvent) {
    e.preventDefault();
    if (!title.trim()) return;
    const res = await api<Todo>('/api/todos', {
      method: 'POST',
      body: JSON.stringify({ title }),
    });
    if (res.success && res.data) {
      setTodos([res.data, ...todos]);
      setTitle('');
    }
  }

  async function toggleTodo(todo: Todo) {
    const res = await api<Todo>(`/api/todos/${todo.id}`, {
      method: 'PUT',
      body: JSON.stringify({ completed: !todo.completed }),
    });
    if (res.success && res.data) {
      setTodos(todos.map(t => t.id === todo.id ? res.data! : t));
    }
  }

  async function deleteTodo(id: number) {
    const res = await api(`/api/todos/${id}`, { method: 'DELETE' });
    if (res.success) setTodos(todos.filter(t => t.id !== id));
  }

  return (
    <div style={styles.container}>
      <h1 style={styles.title}>Todo App</h1>
      <form onSubmit={addTodo} style={styles.form}>
        <input
          type="text"
          value={title}
          onChange={e => setTitle(e.target.value)}
          placeholder="Add a todo..."
          style={styles.input}
        />
        <button type="submit" style={styles.button}>Add</button>
      </form>
      <ul style={styles.list}>
        {todos.map(todo => (
          <li key={todo.id} style={styles.item}>
            <input
              type="checkbox"
              checked={todo.completed}
              onChange={() => toggleTodo(todo)}
              style={styles.checkbox}
            />
            <span style={{...styles.text, ...(todo.completed ? styles.completed : {})}}>
              {todo.title}
            </span>
            <button onClick={() => deleteTodo(todo.id)} style={styles.deleteBtn}>
              Delete
            </button>
          </li>
        ))}
      </ul>
      {todos.length === 0 && <p style={styles.empty}>No todos yet!</p>}
    </div>
  );
}

const styles: Record<string, React.CSSProperties> = {
  container: { maxWidth: 500, margin: '4rem auto', padding: '2rem', fontFamily: 'system-ui, sans-serif' },
  title: { textAlign: 'center', color: '#333', marginBottom: '2rem' },
  form: { display: 'flex', gap: '0.5rem', marginBottom: '2rem' },
  input: { flex: 1, padding: '0.75rem', borderRadius: 6, border: '2px solid #ddd', fontSize: 16 },
  button: { padding: '0.75rem 1.5rem', background: '#667eea', color: '#fff', border: 'none', borderRadius: 6, cursor: 'pointer', fontSize: 16 },
  list: { listStyle: 'none', padding: 0 },
  item: { display: 'flex', alignItems: 'center', gap: '0.75rem', padding: '1rem', background: '#f8f9fa', borderRadius: 6, marginBottom: '0.5rem' },
  checkbox: { width: 20, height: 20 },
  text: { flex: 1 },
  completed: { textDecoration: 'line-through', color: '#999' },
  deleteBtn: { padding: '0.5rem 1rem', background: '#dc3545', color: '#fff', border: 'none', borderRadius: 4, cursor: 'pointer' },
  empty: { textAlign: 'center', color: '#999', marginTop: '2rem' },
};

export default App;
