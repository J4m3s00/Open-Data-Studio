import { useAuth } from "@/auth/AuthProvider";
import { protectedTestQueryOptions } from "@/queries/auth";
import { useSuspenseQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

export const Route = createFileRoute("/_protected/")({
  loader: ({ context }) => {
    return context.queryClient.ensureQueryData(protectedTestQueryOptions);
  },
  component: RouteComponent,
});

function RouteComponent() {
  const { isAuthenticated } = useAuth();
  const { data } = useSuspenseQuery(protectedTestQueryOptions);

  return (
    <div className="container mx-auto p-8">
      <h1 className="text-2xl font-bold mb-4">Protected Home</h1>
      <p className="mb-4">
        Authenticated:{" "}
        <span className="font-semibold">{isAuthenticated.toString()}</span>
      </p>

      <div className="bg-card border rounded-lg p-6 mt-6">
        <h2 className="text-xl font-semibold mb-3">Protected API Response</h2>
        <div className="space-y-2">
          <p>
            <span className="font-medium">Message:</span> {data.message}
          </p>
          <p>
            <span className="font-medium">User ID:</span> {data.user_id}
          </p>
          <p>
            <span className="font-medium">Session ID:</span> {data.session_id}
          </p>
          <p>
            <span className="font-medium">Timestamp:</span> {data.timestamp}
          </p>
        </div>
      </div>
    </div>
  );
}
