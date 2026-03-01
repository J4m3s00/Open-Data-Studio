import { z } from "zod"

export const CreateNoteRequestSchema = z.object({ "content": z.string(), "title": z.string() })
export type CreateNoteRequest = z.infer<typeof CreateNoteRequestSchema>

export const UpdateNoteRequestSchema = z.object({ "content": z.union([z.string(), z.null()]).optional(), "title": z.union([z.string(), z.null()]).optional() })
export type UpdateNoteRequest = z.infer<typeof UpdateNoteRequestSchema>

export const NoteResponseSchema = z.object({ "content": z.string(), "createdAt": z.string(), "id": z.string().uuid(), "title": z.string(), "updatedAt": z.string(), "userId": z.string().uuid() })
export type NoteResponse = z.infer<typeof NoteResponseSchema>
