import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useNavigate } from 'react-router'
import { toast } from 'sonner'
import { authApi, userApi } from '@/services/api'
import { useAuthStore } from '@/stores/authStore'

export function useAuth() {
  const navigate = useNavigate()
  const { login: setAuth, logout: clearAuth, user } = useAuthStore()
  const queryClient = useQueryClient()

  const loginMutation = useMutation({
    mutationFn: (data: { email: string; password: string }) => authApi.login(data).then(r => r.data.data),
    onSuccess: (data) => { setAuth(data.user, data.access_token); toast.success(`Welcome, ${data.user.first_name}!`); navigate('/') },
    onError: (error: any) => toast.error(error.response?.data?.error?.message || 'Login failed'),
  })

  const registerMutation = useMutation({
    mutationFn: (data: any) => authApi.register(data).then(r => r.data.data),
    onSuccess: (data) => { setAuth(data.user, data.access_token); toast.success('Account created!'); navigate('/') },
    onError: (error: any) => toast.error(error.response?.data?.error?.message || 'Registration failed'),
  })

  const logoutMutation = useMutation({
    mutationFn: () => authApi.logout(),
    onSuccess: () => { clearAuth(); queryClient.clear(); navigate('/login') },
    onError: () => { clearAuth(); queryClient.clear(); navigate('/login') },
  })

  const { data: profile } = useQuery({
    queryKey: ['profile'], queryFn: () => userApi.getProfile().then(r => r.data.data),
    enabled: !!user, staleTime: 5 * 60 * 1000,
  })

  return {
    user: profile || user, login: loginMutation.mutate, register: registerMutation.mutate,
    logout: logoutMutation.mutate, isLoggingIn: loginMutation.isPending,
    isRegistering: registerMutation.isPending, isLoggingOut: logoutMutation.isPending,
  }
}
