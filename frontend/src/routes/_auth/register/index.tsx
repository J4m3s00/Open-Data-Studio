import { useAuth } from "@/auth/AuthProvider";
import { Button } from "@/components/ui/button";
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
import { zodResolver } from "@hookform/resolvers/zod";
import { createFileRoute, Link } from "@tanstack/react-router";
import { useForm } from "react-hook-form";
import z from "zod";

export const Route = createFileRoute("/_auth/register/")({
  component: RouteComponent,
  validateSearch: z.object({
    redirect: z.string().optional().catch(undefined),
  }),
});

function RouteComponent() {
  const { register } = useAuth();
  const { redirect } = Route.useSearch();
  const [error, setError] = useState<string | null>(null);

  const formSchema = z
    .object({
      username: z.string().nonempty("Username is required"),
      email: z.email("Invalid email address"),
      password: z.string().min(4, "Password must be at least 6 characters"),
      confirmPassword: z.string(),
    })
    .refine((data) => data.password === data.confirmPassword, {
      message: "Passwords do not match",
      path: ["confirmPassword"],
    });

  type FormData = z.infer<typeof formSchema>;

  const form = useForm<FormData>({
    defaultValues: {
      username: "",
      email: "",
      password: "",
      confirmPassword: "",
    },
    resolver: zodResolver(formSchema),
  });

  async function handleSubmit(data: FormData) {
    try {
      setError(null);
      console.log("Handle register submit", data);
      await register(data.username, data.email, data.password, redirect);
    } catch (err: any) {
      const message = "Registration failed. Please try again.";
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
              name="username"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Username</FormLabel>
                  <FormControl>
                    <Input placeholder="Enter username" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <FormField
              name="email"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Email</FormLabel>
                  <FormControl>
                    <Input placeholder="Enter email" {...field} />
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
                    <Input
                      type="password"
                      placeholder="Enter password"
                      {...field}
                    />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <FormField
              name="confirmPassword"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Confirm password</FormLabel>
                  <FormControl>
                    <Input
                      type="password"
                      placeholder="Confirm password"
                      {...field}
                    />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <div className="flex flex-col gap-2 pt-2">
              <Button type="submit">Register</Button>
              <Link
                to="/login"
                className="text-sm text-center text-muted-foreground hover:text-foreground transition-colors"
              >
                Already have an account? Back to login
              </Link>
            </div>
          </form>
        </Form>
      </div>
    </div>
  );
}
