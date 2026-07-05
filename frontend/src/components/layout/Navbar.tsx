import { Link, useNavigate } from 'react-router'
import { useAuthStore } from '@/stores/authStore'
import { useCartStore } from '@/stores/cartStore'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { ShoppingCart, User, LogOut, Store, LayoutDashboard, Search, Menu } from 'lucide-react'
import { useState } from 'react'

export function Navbar() {
  const { isAuthenticated, user, logout } = useAuthStore()
  const { itemCount } = useCartStore()
  const navigate = useNavigate()
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false)
  const cartCount = itemCount()

  return (
    <header className="sticky top-0 z-50 w-full border-b bg-white/95 backdrop-blur supports-[backdrop-filter]:bg-white/60">
      <div className="container flex h-16 items-center justify-between">
        <Link to="/" className="flex items-center gap-2">
          <div className="h-8 w-8 rounded-lg bg-brand-500 flex items-center justify-center">
            <Store className="h-5 w-5 text-white" />
          </div>
          <span className="text-xl font-bold text-brand-600">Food City</span>
        </Link>

        <nav className="hidden md:flex items-center gap-6">
          <Link to="/restaurants" className="text-sm font-medium text-gray-600 hover:text-brand-600 transition-colors">Restaurants</Link>
          {isAuthenticated && (
            <Link to="/orders" className="text-sm font-medium text-gray-600 hover:text-brand-600 transition-colors">My Orders</Link>
          )}
        </nav>

        <div className="flex items-center gap-3">
          <Button variant="ghost" size="icon" className="hidden md:flex" onClick={() => navigate('/restaurants')}>
            <Search className="h-5 w-5 text-gray-500" />
          </Button>
          <Button variant="ghost" size="icon" className="relative" onClick={() => navigate('/cart')}>
            <ShoppingCart className="h-5 w-5 text-gray-500" />
            {cartCount > 0 && (
              <span className="absolute -top-1 -right-1 h-5 w-5 rounded-full bg-brand-500 text-xs text-white flex items-center justify-center font-medium">{cartCount}</span>
            )}
          </Button>

          {isAuthenticated ? (
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon" className="rounded-full">
                  <div className="h-8 w-8 rounded-full bg-brand-100 flex items-center justify-center">
                    <User className="h-4 w-4 text-brand-600" />
                  </div>
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end" className="w-56">
                <div className="px-3 py-2">
                  <p className="text-sm font-medium">{user?.full_name || user?.first_name}</p>
                  <p className="text-xs text-gray-500">{user?.email}</p>
                </div>
                <DropdownMenuSeparator />
                <DropdownMenuItem onClick={() => navigate('/profile')}><User className="mr-2 h-4 w-4" />Profile</DropdownMenuItem>
                <DropdownMenuItem onClick={() => navigate('/orders')}><Store className="mr-2 h-4 w-4" />My Orders</DropdownMenuItem>
                {user?.role === 'restaurant_owner' && (
                  <DropdownMenuItem onClick={() => navigate('/merchant')}><LayoutDashboard className="mr-2 h-4 w-4" />Merchant Dashboard</DropdownMenuItem>
                )}
                {user?.role === 'admin' && (
                  <DropdownMenuItem onClick={() => navigate('/admin')}><LayoutDashboard className="mr-2 h-4 w-4" />Admin Panel</DropdownMenuItem>
                )}
                <DropdownMenuSeparator />
                <DropdownMenuItem onClick={() => logout()} className="text-red-600"><LogOut className="mr-2 h-4 w-4" />Logout</DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          ) : (
            <div className="hidden md:flex items-center gap-2">
              <Button variant="ghost" onClick={() => navigate('/login')}>Sign In</Button>
              <Button className="bg-brand-500 hover:bg-brand-600" onClick={() => navigate('/register')}>Get Started</Button>
            </div>
          )}

          <Button variant="ghost" size="icon" className="md:hidden" onClick={() => setMobileMenuOpen(!mobileMenuOpen)}>
            <Menu className="h-5 w-5" />
          </Button>
        </div>
      </div>

      {mobileMenuOpen && (
        <div className="md:hidden border-t bg-white px-4 py-3 space-y-2">
          <Link to="/restaurants" className="block py-2 text-sm font-medium text-gray-600" onClick={() => setMobileMenuOpen(false)}>Restaurants</Link>
          {isAuthenticated && (
            <>
              <Link to="/orders" className="block py-2 text-sm font-medium text-gray-600" onClick={() => setMobileMenuOpen(false)}>My Orders</Link>
              <Link to="/profile" className="block py-2 text-sm font-medium text-gray-600" onClick={() => setMobileMenuOpen(false)}>Profile</Link>
            </>
          )}
          {!isAuthenticated && (
            <div className="flex gap-2 pt-2">
              <Button variant="outline" className="flex-1" onClick={() => { navigate('/login'); setMobileMenuOpen(false) }}>Sign In</Button>
              <Button className="flex-1 bg-brand-500 hover:bg-brand-600" onClick={() => { navigate('/register'); setMobileMenuOpen(false) }}>Get Started</Button>
            </div>
          )}
        </div>
      )}
    </header>
  )
}
