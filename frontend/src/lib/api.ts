import axios from "axios";

const api = axios.create({
  baseURL: "http://localhost:3000",
  withCredentials: true,
});

let isRefreshing = false;
let failedQueue: any[] = [];

// Shared token reference that can be updated by AuthProvider
let currentAccessToken: string | null = null;

export const setApiToken = (token: string | null) => {
  currentAccessToken = token;
};

const processQueue = (error: any, token: string | null = null) => {
  failedQueue.forEach((prom) => {
    if (error) {
      prom.reject(error);
    } else {
      prom.resolve(token);
    }
  });

  failedQueue = [];
};

// Request interceptor to add access token to all requests
api.interceptors.request.use(
  (config) => {
    if (currentAccessToken) {
      config.headers.Authorization = `Bearer ${currentAccessToken}`;
    }
    return config;
  },
  (error) => Promise.reject(error),
);

// Response interceptor to handle token refresh on 401
api.interceptors.response.use(
  (response) => response,
  async (error) => {
    const originalRequest = error.config;
    if (error.response?.status === 401 && !originalRequest._retry) {
      if (isRefreshing) {
        return new Promise(function (resolve, reject) {
          failedQueue.push({ resolve, reject });
        })
          .then((token) => {
            originalRequest.headers["Authorization"] = "Bearer " + token;
            return axios(originalRequest);
          })
          .catch((err) => Promise.reject(err));
      }

      originalRequest._retry = true;
      isRefreshing = true;

      try {
        const rs = await axios.post(
          "/auth/refresh",
          {},
          { baseURL: "http://localhost:3000", withCredentials: true },
        );
        const newToken = rs.data.accessToken;

        // Update the shared token reference
        currentAccessToken = newToken;

        processQueue(null, newToken);
        isRefreshing = false;
        originalRequest.headers["Authorization"] = "Bearer " + newToken;
        return axios(originalRequest);
      } catch (err) {
        currentAccessToken = null;
        processQueue(err, null);
        isRefreshing = false;
        return Promise.reject(err);
      }
    }
    return Promise.reject(error);
  },
);

export default api;
