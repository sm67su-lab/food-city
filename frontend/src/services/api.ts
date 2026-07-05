import axios, { AxiosError, InternalAxiosRequestConfig } from 'axios'
import { useAuthStore } from '@/stores/authStore'
import { toast } from 'sonner'

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || '/api/v1'

export const api = axios.create({
  baseURL: API_BASE_URL, headers: { 'Content-Type': 'application/json' }, timeout: 30000,
})

api.interceptors.request.use((config: InternalAxiosRequestConfig) => {
  const token = useAuthStore.getState().accessToken
  if (token) config.headers.Authorization = `Bearer ${token}`
  if (config.method === 'post' && !config.headers['Idempotency-Key']) {
    config.headers['Idempotency-Key'] = crypto.randomUUID()
  }
  return config
}, Promise.reject)

api.interceptors.response.use(
  (response) => response,
  async (error: AxiosError) => {
    const originalRequest = error.config
    if (!originalRequest) return Promise.reject(error)
    if (error.response?.status === 401 && !(originalRequest as any)._retry) {
      (originalRequest as any)._retry = true
      try {
        const res = await axios.post(`${API_BASE_URL}/auth/refresh`, {}, { withCredentials: true })
        const { access_token } = res.data.data
        useAuthStore.setState({ accessToken: access_token })
        originalRequest.headers.Authorization = `Bearer ${access_token}`
        return api(originalRequest)
      } catch { useAuthStore.getState().logout(); window.location.href = '/login'; }
    }
    if (error.response?.status === 403) toast.error('Permission denied')
    if (error.response?.status === 429) toast.error('Too many requests')
    if (error.response && error.response.status >= 500) toast.error('Server error')
    return Promise.reject(error)
  }
)

declare module 'axios' { interface InternalAxiosRequestConfig { _retry?: boolean } }

export const authApi = {
  register: (data: any) => api.post('/auth/register', data),
  login: (data: any) => api.post('/auth/login', data),
  logout: () => api.post('/auth/logout'),
}

export const restaurantApi = {
  list: (params?: Record<string, any>) => api.get('/restaurants', { params }),
  getById: (id: string) => api.get(`/restaurants/${id}`),
  getMenu: (id: string) => api.get(`/restaurants/${id}/menu`),
}

export const cartApi = {
  get: () => api.get('/cart'),
  addItem: (data: any) => api.post('/cart/items', data),
  updateItem: (id: string, data: any) => api.put(`/cart/items/${id}`, data),
  removeItem: (id: string) => api.delete(`/cart/items/${id}`),
  clear: () => api.delete('/cart'),
}

export const orderApi = {
  create: (data: any) => api.post('/orders', data),
  list: () => api.get('/orders'),
  getById: (id: string) => api.get(`/orders/${id}`),
  cancel: (id: string, data: any) => api.post(`/orders/${id}/cancel`, data),
  track: (id: string) => api.get(`/orders/${id}/track`),
}

export const paymentApi = {
  createIntent: (data: any) => api.post('/payments/intent', data),
  confirm: (id: string) => api.post(`/payments/${id}/confirm`),
  getStatus: (id: string) => api.get(`/payments/${id}/status`),
  refund: (data: any) => api.post('/payments/refund', data),
}

export const reviewApi = {
  create: (data: any) => api.post('/reviews', data),
  getById: (id: string) => api.get(`/reviews/${id}`),
}

export const userApi = {
  getProfile: () => api.get('/users/me'),
  updateProfile: (data: any) => api.put('/users/me', data),
  getAddresses: () => api.get('/users/me/addresses'),
  addAddress: (data: any) => api.post('/users/me/addresses', data),
  getOrders: () => api.get('/users/me/orders'),
}
