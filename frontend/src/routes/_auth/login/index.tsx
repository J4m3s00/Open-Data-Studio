import { createFileRoute, Link } from "@tanstack/react-router";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import z from "zod";
import { useState } from "react";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { useAuth } from "@/auth/AuthProvider";
import { Button } from "@/components/ui/button";

export const Route = createFileRoute("/_auth/login/")({
  component: RouteComponent,
  validateSearch: z.object({
    redirect: z.string().optional().catch(undefined),
  }),
});

function RouteComponent() {
  const { login } = useAuth();
  const { redirect } = Route.useSearch();
  const [error, setError] = useState<string | null>(null);

  const formSchema = z.object({
    emailOrUsername: z.string().nonempty("Email or username is required"),
    password: z.string().nonempty("Password is required"),
  });
  type FormData = z.infer<typeof formSchema>;

  const form = useForm<FormData>({
    resolver: zodResolver(formSchema),
  });

  async function handleSubmit(data: FormData) {
    try {
      setError(null);
      await login(data.emailOrUsername, data.password, redirect);
    } catch (err: any) {
      console.log("error: ", err);
      const message = "Login failed. Please check your credentials.";
      setError(message);
    }
  }

  return (
    <div className="flex justify-center py-16">
      <div className="w-md">
        <Form {...form}>
          <form
            onSubmit={form.handleSubmit(handleSubmit)}
            className="space-y-2"
          >
            {error && (
              <div className="bg-destructive/15 text-destructive px-4 py-3 rounded-md text-sm">
                {error}
              </div>
            )}
            <FormField
              name="emailOrUsername"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Email or Username</FormLabel>
                  <FormControl>
                    <Input placeholder="Enter email or username" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <FormField
              name="password"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Password</FormLabel>
                  <FormControl>
                    <Input type="password" placeholder="Password" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <div className="flex flex-col gap-2 pt-2">
              <Button type="submit">Login</Button>
              <Link
                to="/forgot-password"
                className="text-sm text-center text-muted-foreground hover:text-foreground transition-colors"
              >
                Forgot your password?
              </Link>
              <Link
                to="/register"
                className="text-sm text-center text-muted-foreground hover:text-foreground transition-colors"
              >
                Don't have an account? Register
              </Link>
            </div>
          </form>
        </Form>
      </div>
    </div>
  );
}
