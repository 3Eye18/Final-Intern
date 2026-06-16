import { createContext, useContext, useState, useEffect, type ReactNode } from 'react'
import { api, type User } from '../services/api'

interface AuthContextType {
  user: User | null
  loading: boolean
  login: (email: string, password: string) => Promise<{ success: boolean; message?: string }>
  register: (name: string, email: string, password: string) => Promise<{ success: boolean; message?: string }>
  logout: () => void
}

const AuthContext = createContext<AuthContextType | null>(null)

// Provides authentication state (user, loading) and actions (login, register, logout) to all children.
export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<User | null>(null)
  const [loading, setLoading] = useState(true)

  // On mount, check for an existing token and restore the user session.
  useEffect(() => {
    const token = api.getToken()
    if (token) {
      api.getMe().then((res) => {
        if (res.success && res.data) {
          setUser(res.data)
        } else {
          api.logout()
        }
        setLoading(false)
      })
    } else {
      setLoading(false)
    }
  }, [])

  // Authenticates with email/password, stores the JWT, and loads the user profile.
  const login = async (email: string, password: string) => {
    const res = await api.login(email, password)
    if (res.success && res.data) {
      api.setToken(res.data.token)
      const userRes = await api.getMe()
      if (userRes.success && userRes.data) {
        setUser(userRes.data)
      }
      return { success: true }
    }
    return { success: false, message: res.message || 'Login failed' }
  }

  // Creates a new account, stores the JWT, and loads the user profile.
  const register = async (name: string, email: string, password: string) => {
    const res = await api.register(email, password, name)
    if (res.success && res.data) {
      api.setToken(res.data.token)
      return { success: true }
    }
    return { success: false, message: res.message || 'Registration failed' }
  }

  // Clears the stored token and user state.
  const logout = () => {
    api.logout()
    setUser(null)
  }

  return (
    <AuthContext.Provider value={{ user, loading, login, register, logout }}>
      {children}
    </AuthContext.Provider>
  )
}

// Hook to access auth context — throws if used outside AuthProvider.
export function useAuth() {
  const context = useContext(AuthContext)
  if (!context) {
    throw new Error('useAuth must be used within AuthProvider')
  }
  return context
}
