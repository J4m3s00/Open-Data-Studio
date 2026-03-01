import { useAuth } from "@/auth/AuthProvider";
import { Button } from "@/components/ui/button";
import {
  createFileRoute,
  Link,
  Navigate,
  Outlet,
  useLocation,
} from "@tanstack/react-router";

export const Route = createFileRoute("/_protected")({
  component: ProtectedLayout,
});

function ProtectedLayout() {
  const { isAuthenticated, logout } = useAuth();
  const location = useLocation();

  if (!isAuthenticated) {
    // Don't add redirect param if we're already going to root or login
    const shouldRedirect = location.pathname !== "/" && location.pathname !== "/login";
    return (
      <Navigate
        to="/login"
        search={shouldRedirect ? { redirect: location.pathname } : undefined}
      />
    );
  }

  return (
    <div className="min-h-screen flex flex-col">
      <nav className="border-b bg-background">
        <div className="container mx-auto px-4 py-3 flex items-center justify-between">
          <div className="flex items-center gap-6">
            <Link
              to="/"
              className="text-foreground hover:text-foreground/80 font-medium"
            >
              Home
            </Link>
            <Link
              to="/notes"
              className="text-foreground hover:text-foreground/80 font-medium"
            >
              Notes
            </Link>
          </div>
          <div>
            <Button onClick={logout} variant="outline">
              Logout
            </Button>
          </div>
        </div>
      </nav>
      <main className="flex-1">
        <Outlet />
      </main>
    </div>
  );
}
