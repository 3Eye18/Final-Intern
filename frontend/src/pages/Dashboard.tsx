import { useState, useEffect } from 'react'
import {
  Box,
  Typography,
  Paper,
  Button,
  Dialog,
  DialogTitle,
  DialogContent,
  DialogActions,
  TextField,
  Grid,
  CircularProgress,
  Alert,
} from '@mui/material'
import { api, type ClassWithRole } from '../services/api'
import { useAuth } from '../context/AuthContext'
import ClassCard from '../components/ClassCard'
import Header from '../components/Header'

// Main dashboard page — shows the user's classes and provides create/join dialogs.
export default function Dashboard() {
  const { user, logout } = useAuth()
  const [classes, setClasses] = useState<ClassWithRole[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [createDialogOpen, setCreateDialogOpen] = useState(false)
  const [joinDialogOpen, setJoinDialogOpen] = useState(false)
  const [className, setClassName] = useState('')
  const [classDescription, setClassDescription] = useState('')
  const [classCode, setClassCode] = useState('')
  const [actionLoading, setActionLoading] = useState(false)

  useEffect(() => {
    loadClasses()
  }, [])

  // Fetches the user's class list from the API.
  const loadClasses = async () => {
    setLoading(true)
    const res = await api.getClasses()
    if (res.success && res.data) {
      setClasses(res.data)
    } else {
      setError('Failed to load classes')
    }
    setLoading(false)
  }

  // Creates a new class and refreshes the list.
  const handleCreateClass = async () => {
    if (!className.trim()) return
    setActionLoading(true)
    const res = await api.createClass(className, classDescription)
    if (res.success) {
      setCreateDialogOpen(false)
      setClassName('')
      setClassDescription('')
      loadClasses()
    } else {
      setError(res.message || 'Failed to create class')
    }
    setActionLoading(false)
  }

  // Joins a class via code and refreshes the list.
  const handleJoinClass = async () => {
    if (!classCode.trim()) return
    setActionLoading(true)
    const res = await api.joinClass(classCode)
    if (res.success) {
      setJoinDialogOpen(false)
      setClassCode('')
      loadClasses()
    } else {
      setError(res.message || 'Failed to join class')
    }
    setActionLoading(false)
  }

  return (
    <Box sx={{ minHeight: '100vh', bgcolor: '#f5f5f5' }}>
      <Header user={user} onLogout={logout} />

      <Box sx={{ p: 3 }}>
        <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', mb: 3 }}>
          <Typography variant="h5" fontWeight={600}>
            My Classes
          </Typography>
          <Box sx={{ display: 'flex', gap: 2 }}>
            <Button variant="outlined" onClick={() => setJoinDialogOpen(true)}>
              Join Class
            </Button>
            <Button variant="contained" onClick={() => setCreateDialogOpen(true)}>
              Create Class
            </Button>
          </Box>
        </Box>

        {error && (
          <Alert severity="error" onClose={() => setError('')} sx={{ mb: 2 }}>
            {error}
          </Alert>
        )}

        {loading ? (
          <Box sx={{ display: 'flex', justifyContent: 'center', p: 4 }}>
            <CircularProgress />
          </Box>
        ) : classes.length === 0 ? (
          <Paper sx={{ p: 4, textAlign: 'center' }}>
            <Typography color="text.secondary">
              No classes yet. Create or join a class to get started.
            </Typography>
          </Paper>
        ) : (
          <Grid container spacing={3}>
            {classes.map((classItem) => (
              <Grid size={{ xs: 12, sm: 6, md: 4 }} key={classItem.id}>
                <ClassCard classData={classItem} />
              </Grid>
            ))}
          </Grid>
        )}
      </Box>

      <Dialog open={createDialogOpen} onClose={() => setCreateDialogOpen(false)} maxWidth="sm" fullWidth>
        <DialogTitle>Create New Class</DialogTitle>
        <DialogContent>
          <TextField
            fullWidth
            label="Class Name"
            value={className}
            onChange={(e) => setClassName(e.target.value)}
            margin="normal"
            required
          />
          <TextField
            fullWidth
            label="Description"
            value={classDescription}
            onChange={(e) => setClassDescription(e.target.value)}
            margin="normal"
            multiline
            rows={3}
          />
        </DialogContent>
        <DialogActions>
          <Button onClick={() => setCreateDialogOpen(false)}>Cancel</Button>
          <Button onClick={handleCreateClass} variant="contained" disabled={actionLoading}>
            {actionLoading ? 'Creating...' : 'Create'}
          </Button>
        </DialogActions>
      </Dialog>

      <Dialog open={joinDialogOpen} onClose={() => setJoinDialogOpen(false)} maxWidth="sm" fullWidth>
        <DialogTitle>Join Class</DialogTitle>
        <DialogContent>
          <TextField
            fullWidth
            label="Class Code"
            value={classCode}
            onChange={(e) => setClassCode(e.target.value)}
            margin="normal"
            required
            helperText="Enter the class code"
          />
        </DialogContent>
        <DialogActions>
          <Button onClick={() => setJoinDialogOpen(false)}>Cancel</Button>
          <Button onClick={handleJoinClass} variant="contained" disabled={actionLoading}>
            {actionLoading ? 'Joining...' : 'Join'}
          </Button>
        </DialogActions>
      </Dialog>
    </Box>
  )
}
