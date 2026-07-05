export interface User {
  id: string; email: string; first_name: string; last_name: string;
  full_name: string; role: 'customer' | 'restaurant_owner' | 'delivery_agent' | 'admin';
  email_verified: boolean; created_at: string;
}

export interface AuthResponse {
  user: User; access_token: string; refresh_token: string; expires_in: number;
}

export interface Address {
  id: string; label?: string; street: string; city: string; state: string;
  postal_code: string; country: string; latitude?: number; longitude?: number;
  is_default: boolean; delivery_instructions?: string;
}

export interface Restaurant {
  id: string; name: string; description?: string; cuisine_type: string;
  rating: number; rating_count: number; delivery_fee: number; minimum_order: number;
  estimated_delivery_time: number; logo_url?: string; banner_url?: string;
  is_active: boolean; street: string; city: string; state: string; phone: string;
}

export interface MenuCategory {
  id: string; name: string; description?: string; sort_order: number;
}

export interface MenuItem {
  id: string; restaurant_id: string; category_id?: string; name: string;
  description?: string; price: number; image_url?: string; is_available: boolean;
  is_vegetarian: boolean; is_vegan: boolean; is_gluten_free: boolean;
  spice_level?: number; preparation_time: number; calories?: number;
  ingredients?: string[]; allergens?: string[]; options?: MenuItemOption[];
}

export interface MenuItemOption {
  id: string; name: string; is_required: boolean; max_selections: number;
  choices: MenuItemOptionChoice[];
}

export interface MenuItemOptionChoice {
  id: string; name: string; additional_price: number;
}

export interface CartItem {
  id: string; menu_item_id: string; menu_item_name: string;
  menu_item_price: number; menu_item_image?: string; quantity: number;
  selected_options?: SelectedOption[]; special_instructions?: string; subtotal: number;
}

export interface SelectedOption {
  option_id: string; choice_id: string; option_name?: string;
  choice_name?: string; additional_price?: number;
}

export type OrderStatus = 'pending' | 'confirmed' | 'preparing' | 'ready' | 'out_for_delivery' | 'delivered' | 'cancelled';

export interface Order {
  id: string; order_number: string; status: OrderStatus;
  restaurant: { id: string; name: string; phone: string };
  items: OrderItem[]; subtotal: number; delivery_fee: number; tax: number;
  discount: number; tip: number; total: number; delivery_address: Address;
  estimated_delivery_time?: string; created_at: string;
}

export interface OrderItem {
  id: string; menu_item_id: string; menu_item_name: string;
  menu_item_price: number; quantity: number; selected_options?: SelectedOption[];
  special_instructions?: string; subtotal: number;
}

export interface PaymentIntent {
  client_secret: string; payment_intent_id: string; status: string;
  amount: number; currency: string;
}

export interface Review {
  id: string; order_id: string; restaurant_rating: number;
  food_rating: number; delivery_rating?: number; comment?: string; created_at: string;
}

export interface ApiResponse<T> {
  success: boolean; data?: T; error?: { code: string; message: string };
}

export interface PaginatedResponse<T> {
  data: T[];
  pagination: { page: number; per_page: number; total: number; total_pages: number };
}
