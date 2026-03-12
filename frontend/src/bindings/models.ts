// Auto-generated TypeScript types from backend models
// Run `cargo test` in the backend folder to regenerate

export interface Item {
  id: number;
  name: string;
  created_at: string;
}

export interface CreateItem {
  name: string;
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  message?: string;
}
