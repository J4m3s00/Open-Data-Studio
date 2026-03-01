import api from "@/lib/api";
import { queryOptions } from "@tanstack/react-query";

export interface ProtectedTestResponse {
  message: string;
  user_id: string;
  session_id: string;
  timestamp: string;
}

export const protectedTestQueryOptions = queryOptions({
  queryKey: ["protected-test"],
  queryFn: async (): Promise<ProtectedTestResponse> => {
    const response = await api.get("/auth/protected-test");
    return response.data;
  },
});

export interface MeResponse {
  id: string;
  username: string;
  email: string;
}

export const meQueryOptions = queryOptions({
  queryKey: ["me"],
  queryFn: async (): Promise<MeResponse> => {
    const response = await api.get("/auth/me");
    return response.data;
  },
});
