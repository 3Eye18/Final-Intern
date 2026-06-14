const API_BASE = import.meta.env.VITE_API_URL || 'http://localhost:3000'

export interface ApiResponse<T> {
  success: boolean
  data: T | null
  message: string | null
}

export interface User {
  id: string
  email: string
  name: string
  avatar: string | null
  verified: boolean
  created: string
  updated: string
}

export interface ClassWithRole {
  id: string
  name: string
  description: string | null
  classCode: string
  coverImage: string | null
  allowStudentPosts: boolean | null
  created: string
  updated: string
  role: 'teacher' | 'student'
  isHeadTeacher: boolean
}

class ApiService {
  private token: string | null = null

  setToken(token: string | null) {
    this.token = token
    if (token) {
      localStorage.setItem('token', token)
    } else {
      localStorage.removeItem('token')
    }
  }

  getToken(): string | null {
    if (!this.token) {
      this.token = localStorage.getItem('token')
    }
    return this.token
  }

  private async request<T>(
    method: string,
    endpoint: string,
    data?: unknown,
  ): Promise<ApiResponse<T>> {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json',
    }

    const token = this.getToken()
    if (token) {
      headers['Authorization'] = `Bearer ${token}`
    }

    const res = await fetch(`${API_BASE}${endpoint}`, {
      method,
      headers,
      body: data ? JSON.stringify(data) : undefined,
    })

    const text = await res.text()
    try {
      return JSON.parse(text)
    } catch {
      return {
        success: false,
        data: null,
        message: text || `HTTP ${res.status}`,
      }
    }
  }

  async get<T>(endpoint: string): Promise<ApiResponse<T>> {
    return this.request<T>('GET', endpoint)
  }

  async post<T>(endpoint: string, data?: unknown): Promise<ApiResponse<T>> {
    return this.request<T>('POST', endpoint, data)
  }

  async put<T>(endpoint: string, data?: unknown): Promise<ApiResponse<T>> {
    return this.request<T>('PUT', endpoint, data)
  }

  async delete<T>(endpoint: string): Promise<ApiResponse<T>> {
    return this.request<T>('DELETE', endpoint)
  }

  // Auth
  async register(email: string, password: string, name: string) {
    return this.post<{ token: string; user: User }>('/api/auth/register', {
      email,
      password,
      password_confirm: password,
      name,
    })
  }

  async login(identity: string, password: string) {
    return this.post<{ token: string; user: User }>('/api/auth/login', {
      identity,
      password,
    })
  }

  async getMe() {
    return this.get<User>('/api/auth/me')
  }

  async logout() {
    this.setToken(null)
  }

  // Classes
  async getClasses() {
    return this.get<ClassWithRole[]>('/api/classes')
  }

  async createClass(name: string, description: string) {
    return this.post<ClassWithRole>('/api/classes', { name, description })
  }

  async joinClass(classCode: string) {
    return this.post('/api/classes/join', { classCode })
  }

  async getClassByCode(code: string) {
    return this.get<ClassWithRole>(`/api/classes/code/${code}`)
  }
}

export const api = new ApiService()
