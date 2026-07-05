import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import type { CartItem } from '@/types'

interface CartState {
  restaurantId: string | null; items: CartItem[];
  total: () => number; itemCount: () => number;
  addItem: (item: CartItem, restaurantId: string) => { success: boolean; message?: string };
  updateQuantity: (itemId: string, quantity: number) => void;
  removeItem: (itemId: string) => void;
  clearCart: () => void;
}

export const useCartStore = create<CartState>()(
  persist(
    (set, get) => ({
      restaurantId: null, items: [],
      total: () => get().items.reduce((sum, item) => sum + item.subtotal, 0),
      itemCount: () => get().items.reduce((sum, item) => sum + item.quantity, 0),
      addItem: (item, restaurantId) => {
        if (get().restaurantId && get().restaurantId !== restaurantId) {
          return { success: false, message: 'Cart has items from another restaurant' };
        }
        set((state) => {
          const existing = state.items.findIndex(i => i.menu_item_id === item.menu_item_id && JSON.stringify(i.selected_options) === JSON.stringify(item.selected_options));
          if (existing >= 0) {
            const newItems = [...state.items];
            newItems[existing] = { ...newItems[existing], quantity: newItems[existing].quantity + item.quantity, subtotal: newItems[existing].subtotal + item.subtotal };
            return { items: newItems, restaurantId };
          }
          return { items: [...state.items, item], restaurantId };
        });
        return { success: true };
      },
      updateQuantity: (itemId, quantity) => {
        if (quantity <= 0) { get().removeItem(itemId); return; }
        set((s) => ({ items: s.items.map(i => i.id === itemId ? { ...i, quantity, subtotal: (i.subtotal / i.quantity) * quantity } : i) }));
      },
      removeItem: (itemId) => set((s) => { const items = s.items.filter(i => i.id !== itemId); return { items, restaurantId: items.length === 0 ? null : s.restaurantId }; }),
      clearCart: () => set({ items: [], restaurantId: null }),
    }),
    { name: 'food-city-cart' }
  )
)
