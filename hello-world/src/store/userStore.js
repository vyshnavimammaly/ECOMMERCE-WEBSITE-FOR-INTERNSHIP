import { writable } from "svelte/store";

export const isLoggedIn = writable(false);
export const isAdmin = writable(false);
export const userEmail = writable("");
export const purchaseHistory = writable([]);


// Load user from localStorage on app start
const storedUser = localStorage.getItem("user");
if (storedUser) {
  try {
    const user = JSON.parse(storedUser);
    isLoggedIn.set(true);
    isAdmin.set(user.is_admin === true);
    userEmail.set(user.email || "");
  } catch (err) {
    console.error("Failed to parse stored user:", err);
  }
}
