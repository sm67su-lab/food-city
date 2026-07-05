import { useQuery } from '@tanstack/react-query'
import { restaurantApi } from '@/services/api'

export function useRestaurants(params?: Record<string, any>) {
  return useQuery({
    queryKey: ['restaurants', params],
    queryFn: () => restaurantApi.list(params).then(r => r.data.data),
    staleTime: 2 * 60 * 1000,
  })
}

export function useRestaurant(id: string) {
  return useQuery({
    queryKey: ['restaurant', id],
    queryFn: () => restaurantApi.getById(id).then(r => r.data.data),
    enabled: !!id, staleTime: 5 * 60 * 1000,
  })
}

export function useRestaurantMenu(id: string) {
  return useQuery({
    queryKey: ['menu', id],
    queryFn: () => restaurantApi.getMenu(id).then(r => r.data.data),
    enabled: !!id, staleTime: 5 * 60 * 1000,
  })
}
