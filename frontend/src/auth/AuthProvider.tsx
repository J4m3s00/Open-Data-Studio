import api, { setApiToken } from "@/lib/api";
import { useNavigate } from "@tanstack/react-router";
import React, { createContext, useContext, useState } from "react";

type AuthContextType = {
  isAuthenticated: boolean;
  accessToken: string | null;
  setAccessToken: (t: string | null) => void;
  login: (emailOrUsername: string, password: string, redirect?: string) => Promise<void>;
  logout: () => Promise<void>;
  register: (
    username: string,
    email: string,
    password: string,
    redirect?: string,
  ) => Promise<void>;
};

const AuthContext = createContext<AuthContextType | undefined>(undefined);

type AuthProviderProps = {
  children: any;
  initialAuth: { token: string | null };
};

export const AuthProvider: React.FC<AuthProviderProps> = ({
  children,
  initialAuth,
}) => {
  const [accessToken, setAccessToken] = useState<string | null>(
    initialAuth.token,
  );
  const navigate = useNavigate();

  // Sync token with API whenever it changes
  React.useEffect(() => {
    setApiToken(accessToken);
  }, [accessToken]);

  const login = async (emailOrUsername: string, password: string, redirect?: string) => {
    const resp = await api.post("/auth/login", { emailOrUsername, password });
    const token = resp.data.accessToken;
    setAccessToken(token);
    setApiToken(token);
    navigate({ to: redirect || "/" });
  };

  const logout = async () => {
    await api.post("/auth/logout");
    setAccessToken(null);
    setApiToken(null);
    navigate({ to: "/login" });
  };

  const register = async (
    username: string,
    email: string,
    password: string,
    redirect?: string,
  ) => {
    const resp = await api.post("/auth/register", {
      username,
      email,
      password,
    });
    const token = resp.data.accessToken;
    setAccessToken(token);
    setApiToken(token);
    navigate({ to: redirect || "/" });
  };

  return (
    <AuthContext.Provider
      value={{
        accessToken,
        isAuthenticated: accessToken !== null,
        setAccessToken,
        register,
        login,
        logout,
      }}
    >
      {children}
    </AuthContext.Provider>
  );
};

export const useAuth = () => {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error("useAuth must be inside AuthProvider");
  return ctx;
};
