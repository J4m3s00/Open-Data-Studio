import { z } from "zod"

export const RegisterRequestSchema = z.object({ "email": z.string(), "password": z.string(), "username": z.string() })
export type RegisterRequest = z.infer<typeof RegisterRequestSchema>

export const LoginRequestSchema = z.object({ "emailOrUsername": z.string(), "password": z.string() })
export type LoginRequest = z.infer<typeof LoginRequestSchema>

export const TokenResponseSchema = z.object({ "accessToken": z.string(), "expiresIn": z.number().int() })
export type TokenResponse = z.infer<typeof TokenResponseSchema>
