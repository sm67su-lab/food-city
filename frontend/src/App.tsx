import { Routes, Route } from 'react-router'
import { MainLayout } from '@/components/layout/MainLayout'
import { HomePage } from '@/pages/customer/HomePage'
import { RestaurantsPage } from '@/pages/customer/RestaurantsPage'
import { RestaurantDetailPage } from '@/pages/customer/RestaurantDetailPage'
import { CartPage } from '@/pages/customer/CartPage'
import { CheckoutPage } from '@/pages/customer/CheckoutPage'
import { OrdersPage } from '@/pages/customer/OrdersPage'
import { OrderTrackingPage } from '@/pages/customer/OrderTrackingPage'
import { ProfilePage } from '@/pages/customer/ProfilePage'
import { ReviewPage } from '@/pages/customer/ReviewPage'
import { LoginPage } from '@/pages/customer/LoginPage'
import { RegisterPage } from '@/pages/customer/RegisterPage'
import { MerchantDashboardPage } from '@/pages/merchant/MerchantDashboardPage'
import { MerchantOrdersPage } from '@/pages/merchant/MerchantOrdersPage'
import { MerchantMenuPage } from '@/pages/merchant/MerchantMenuPage'
import { AdminDashboardPage } from '@/pages/admin/AdminDashboardPage'
import { AdminUsersPage } from '@/pages/admin/AdminUsersPage'
import { AdminRestaurantsPage } from '@/pages/admin/AdminRestaurantsPage'
import { NotFoundPage } from '@/pages/NotFoundPage'

function App() {
  return (
    <Routes>
      <Route path="/login" element={<LoginPage />} />
      <Route path="/register" element={<RegisterPage />} />
      <Route element={<MainLayout />}>
        <Route path="/" element={<HomePage />} />
        <Route path="/restaurants" element={<RestaurantsPage />} />
        <Route path="/restaurants/:id" element={<RestaurantDetailPage />} />
        <Route path="/cart" element={<CartPage />} />
        <Route path="/checkout" element={<CheckoutPage />} />
        <Route path="/orders" element={<OrdersPage />} />
        <Route path="/orders/:id/track" element={<OrderTrackingPage />} />
        <Route path="/profile" element={<ProfilePage />} />
        <Route path="/reviews/:orderId" element={<ReviewPage />} />
        <Route path="/merchant" element={<MerchantDashboardPage />} />
        <Route path="/merchant/orders" element={<MerchantOrdersPage />} />
        <Route path="/merchant/menu" element={<MerchantMenuPage />} />
        <Route path="/admin" element={<AdminDashboardPage />} />
        <Route path="/admin/users" element={<AdminUsersPage />} />
        <Route path="/admin/restaurants" element={<AdminRestaurantsPage />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  )
}

export default App
