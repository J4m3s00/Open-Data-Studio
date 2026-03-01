import { Outlet, createRootRouteWithContext } from "@tanstack/react-router";
import { QueryClient } from "@tanstack/react-query";
import { AuthProvider } from "@/auth/AuthProvider";
import api, { setApiToken } from "@/lib/api";

interface RouterContext {
  queryClient: QueryClient;
}

export const Route = createRootRouteWithContext<RouterContext>()({
  beforeLoad: async () => {
    // Initialize auth by attempting to refresh token
    try {
      const resp = await api.post("/auth/refresh");
      const token = resp.data.accessToken;
      setApiToken(token);
      return {
        initialAuth: { token },
      };
    } catch (e) {
      setApiToken(null);
      return {
        initialAuth: { token: null },
      };
    }
  },
  component: RootComponent,
});

function RootComponent() {
  const { initialAuth } = Route.useRouteContext();

  return (
    <AuthProvider initialAuth={initialAuth}>
      <Outlet />
    </AuthProvider>
  );
}
