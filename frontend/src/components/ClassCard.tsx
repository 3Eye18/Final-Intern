import { useNavigate } from 'react-router-dom'
import { Paper, Typography, Box, Chip } from '@mui/material'
import type { ClassWithRole } from '../services/api'

interface ClassCardProps {
  classData: ClassWithRole
}

// Displays a single class as a Material UI card with name, description, role chip, join code, and admin badge.
export default function ClassCard({ classData }: ClassCardProps) {
  const navigate = useNavigate()
  const roleColors = {
    teacher: '#1976d2',
    student: '#388e3c',
  }

  return (
    <Paper
      elevation={2}
      onClick={() => navigate(`/classes/${classData.id}`)}
      sx={{
        p: 3,
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        cursor: 'pointer',
        transition: 'transform 0.2s, box-shadow 0.2s',
        '&:hover': {
          transform: 'translateY(-4px)',
          boxShadow: 4,
        },
      }}
    >
      <Box sx={{ flex: 1 }}>
        <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', mb: 1 }}>
          <Typography variant="h6" fontWeight={600} noWrap>
            {classData.name}
          </Typography>
          <Chip
            label={classData.role}
            size="small"
            sx={{
              bgcolor: roleColors[classData.role],
              color: 'white',
              textTransform: 'capitalize',
            }}
          />
        </Box>
        {classData.description && (
          <Typography variant="body2" color="text.secondary" sx={{ mb: 2 }}>
            {classData.description}
          </Typography>
        )}
      </Box>

      <Box sx={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', mt: 2 }}>
        <Box sx={{ display: 'flex', alignItems: 'center', gap: 0.5 }}>
          <Typography variant="caption" color="text.secondary">
            Code:
          </Typography>
          <Typography variant="body2" fontWeight={500}>
            {classData.classCode}
          </Typography>
        </Box>
        {classData.isHeadTeacher && (
          <Chip label="Admin" size="small" color="warning" variant="outlined" />
        )}
      </Box>
    </Paper>
  )
}
