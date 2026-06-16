import { useState, useEffect } from 'react'
import { useParams, useNavigate } from 'react-router-dom'
import {
  Box, Typography, Paper, Button, Dialog, DialogTitle, DialogContent,
  DialogActions, TextField, Chip, CircularProgress, Alert, Divider, List, ListItem, ListItemText,
} from '@mui/material'
import { api, type ClassWithRole } from '../services/api'
import { useAuth } from '../context/AuthContext'
import Header from '../components/Header'

interface Member {
  id: string
  name: string
  email: string
  isHeadTeacher: boolean
}

interface MembersResponse {
  teachers: Member[]
  students: Member[]
}

export default function ClassDetail() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { user, logout } = useAuth()
  const [classData, setClassData] = useState<ClassWithRole | null>(null)
  const [members, setMembers] = useState<MembersResponse | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [editOpen, setEditOpen] = useState(false)
  const [deleteOpen, setDeleteOpen] = useState(false)
  const [editName, setEditName] = useState('')
  const [editDescription, setEditDescription] = useState('')
  const [actionLoading, setActionLoading] = useState(false)

  useEffect(() => {
    if (id) loadData()
  }, [id])

  const loadData = async () => {
    if (!id) return
    setLoading(true)
    const [classRes, membersRes] = await Promise.all([
      api.getClassById(id),
      api.get<MembersResponse>(`/api/classes/${id}/members`),
    ])
    if (classRes.success && classRes.data) {
      setClassData(classRes.data)
      setEditName(classRes.data.name || '')
      setEditDescription(classRes.data.description || '')
    } else {
      setError('Failed to load class')
    }
    if (membersRes.success && membersRes.data) {
      setMembers(membersRes.data)
    }
    setLoading(false)
  }

  const handleEdit = async () => {
    if (!id || !editName.trim()) return
    setActionLoading(true)
    const res = await api.updateClass(id, { name: editName, description: editDescription })
    if (res.success) {
      setEditOpen(false)
      loadData()
    } else {
      setError(res.message || 'Failed to update class')
    }
    setActionLoading(false)
  }

  const handleDelete = async () => {
    if (!id) return
    setActionLoading(true)
    const res = await api.deleteClass(id)
    if (res.success) {
      navigate('/')
    } else {
      setError(res.message || 'Failed to delete class')
    }
    setActionLoading(false)
    setDeleteOpen(false)
  }

  if (loading) {
    return (
      <Box sx={{ minHeight: '100vh', bgcolor: '#f5f5f5' }}>
        <Header user={user} onLogout={logout} />
        <Box sx={{ display: 'flex', justifyContent: 'center', p: 4 }}><CircularProgress /></Box>
      </Box>
    )
  }

  if (!classData) {
    return (
      <Box sx={{ minHeight: '100vh', bgcolor: '#f5f5f5' }}>
        <Header user={user} onLogout={logout} />
        <Box sx={{ p: 3 }}><Alert severity="error">Class not found</Alert></Box>
      </Box>
    )
  }

  const isTeacher = classData.role === 'teacher'
  const isHeadTeacher = classData.isHeadTeacher

  return (
    <Box sx={{ minHeight: '100vh', bgcolor: '#f5f5f5' }}>
      <Header user={user} onLogout={logout} />
      <Box sx={{ p: 3, maxWidth: 800, mx: 'auto' }}>
        {error && <Alert severity="error" onClose={() => setError('')} sx={{ mb: 2 }}>{error}</Alert>}

        <Paper sx={{ p: 3, mb: 3 }}>
          <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start' }}>
            <Box>
              <Typography variant="h5" fontWeight={600}>{classData.name}</Typography>
              <Typography variant="body2" color="text.secondary" sx={{ mt: 1 }}>
                {classData.description || 'No description'}
              </Typography>
              <Typography variant="caption" color="text.secondary" sx={{ mt: 1, display: 'block' }}>
                Code: <strong>{classData.classCode}</strong>
              </Typography>
            </Box>
            <Box sx={{ display: 'flex', gap: 1, alignItems: 'center' }}>
              <Chip label={classData.role} size="small" color={isTeacher ? 'primary' : 'success'} />
              {isHeadTeacher && <Chip label="Admin" size="small" color="warning" variant="outlined" />}
            </Box>
          </Box>
          {isTeacher && (
            <Box sx={{ mt: 2, display: 'flex', gap: 1 }}>
              <Button variant="outlined" onClick={() => setEditOpen(true)}>Edit</Button>
              {isHeadTeacher && (
                <Button variant="outlined" color="error" onClick={() => setDeleteOpen(true)}>Delete</Button>
              )}
            </Box>
          )}
        </Paper>

        {members && (
          <Paper sx={{ p: 3 }}>
            <Typography variant="h6" fontWeight={600} sx={{ mb: 2 }}>Members</Typography>
            {members.teachers.length > 0 && (
              <>
                <Typography variant="subtitle2" color="text.secondary" sx={{ mb: 1 }}>Teachers</Typography>
                <List dense>
                  {members.teachers.map((t) => (
                    <ListItem key={t.id}>
                      <ListItemText primary={t.name} secondary={t.email} />
                      {t.isHeadTeacher && <Chip label="Admin" size="small" color="warning" variant="outlined" />}
                    </ListItem>
                  ))}
                </List>
              </>
            )}
            {members.students.length > 0 && (
              <>
                <Divider sx={{ my: 1 }} />
                <Typography variant="subtitle2" color="text.secondary" sx={{ mb: 1, mt: 1 }}>Students</Typography>
                <List dense>
                  {members.students.map((s) => (
                    <ListItem key={s.id}>
                      <ListItemText primary={s.name} secondary={s.email} />
                    </ListItem>
                  ))}
                </List>
              </>
            )}
            {members.teachers.length === 0 && members.students.length === 0 && (
              <Typography color="text.secondary">No members yet</Typography>
            )}
          </Paper>
        )}

        <Dialog open={editOpen} onClose={() => setEditOpen(false)} maxWidth="sm" fullWidth>
          <DialogTitle>Edit Class</DialogTitle>
          <DialogContent>
            <TextField fullWidth label="Class Name" value={editName} onChange={(e) => setEditName(e.target.value)} margin="normal" required />
            <TextField fullWidth label="Description" value={editDescription} onChange={(e) => setEditDescription(e.target.value)} margin="normal" multiline rows={3} />
          </DialogContent>
          <DialogActions>
            <Button onClick={() => setEditOpen(false)}>Cancel</Button>
            <Button onClick={handleEdit} variant="contained" disabled={actionLoading}>{actionLoading ? 'Saving...' : 'Save'}</Button>
          </DialogActions>
        </Dialog>

        <Dialog open={deleteOpen} onClose={() => setDeleteOpen(false)}>
          <DialogTitle>Delete Class?</DialogTitle>
          <DialogContent>
            <Typography>Are you sure? This will permanently remove the class and all enrollments.</Typography>
          </DialogContent>
          <DialogActions>
            <Button onClick={() => setDeleteOpen(false)}>Cancel</Button>
            <Button onClick={handleDelete} color="error" variant="contained" disabled={actionLoading}>
              {actionLoading ? 'Deleting...' : 'Delete'}
            </Button>
          </DialogActions>
        </Dialog>
      </Box>
    </Box>
  )
}
