import { useQuery } from '@tanstack/react-query'
import { api } from '@kubuno/sdk'

/**
 * Demo mode, as reported by the keestore server (`GET /keestore/settings`).
 * In the demo the breach check (an external service) is refused by the server,
 * so the interface does not offer it.
 */
export function useKeestoreDemo(): boolean {
  const { data } = useQuery({
    queryKey: ['keestore-module-info'],
    queryFn: () => api.get<{ demo?: boolean }>('/keestore/settings').then(r => r.data),
    staleTime: Infinity,
  })
  return data?.demo === true
}
