import { Link } from 'react-router'
import { Store, Mail, Phone, MapPin } from 'lucide-react'

export function Footer() {
  return (
    <footer className="border-t bg-gray-50">
      <div className="container py-12">
        <div className="grid grid-cols-1 md:grid-cols-4 gap-8">
          <div className="space-y-4">
            <Link to="/" className="flex items-center gap-2">
              <div className="h-8 w-8 rounded-lg bg-brand-500 flex items-center justify-center">
                <Store className="h-5 w-5 text-white" />
              </div>
              <span className="text-xl font-bold text-brand-600">Food City</span>
            </Link>
            <p className="text-sm text-gray-500">Your favorite food, delivered fast. Connecting hungry customers with the best local restaurants.</p>
          </div>
          <div>
            <h3 className="font-semibold mb-4">Quick Links</h3>
            <ul className="space-y-2">
              <li><Link to="/restaurants" className="text-sm text-gray-500 hover:text-brand-600">Browse Restaurants</Link></li>
              <li><Link to="/register" className="text-sm text-gray-500 hover:text-brand-600">Become a Partner</Link></li>
            </ul>
          </div>
          <div>
            <h3 className="font-semibold mb-4">Support</h3>
            <ul className="space-y-2">
              <li><span className="text-sm text-gray-500">Help Center</span></li>
              <li><span className="text-sm text-gray-500">Track Order</span></li>
              <li><span className="text-sm text-gray-500">Refunds</span></li>
            </ul>
          </div>
          <div>
            <h3 className="font-semibold mb-4">Contact</h3>
            <ul className="space-y-2">
              <li className="flex items-center gap-2 text-sm text-gray-500"><Mail className="h-4 w-4" />support@foodcity.com</li>
              <li className="flex items-center gap-2 text-sm text-gray-500"><Phone className="h-4 w-4" />1-800-FOODCITY</li>
              <li className="flex items-center gap-2 text-sm text-gray-500"><MapPin className="h-4 w-4" />San Francisco, CA</li>
            </ul>
          </div>
        </div>
        <div className="mt-8 pt-8 border-t text-center text-sm text-gray-400">
          © {new Date().getFullYear()} Food City. All rights reserved.
        </div>
      </div>
    </footer>
  )
}
