<script>
  import { createEventDispatcher } from "svelte";
  import { isAdmin, isLoggedIn, userEmail } from "./store/userStore"; // ✅ import all stores
  const dispatch = createEventDispatcher();

  let email = "";
  let password = "";

  async function login() {
    try {
      const res = await fetch("http://127.0.0.1:3000/login", {
        method: "POST",
        headers: {
          "Content-Type": "application/json"
        },
        body: JSON.stringify({ email, password })
      });

      if (!res.ok) {
        const err = await res.text();
        alert("Login failed: " + err);
        return;
      }

      const data = await res.json();

// persist
localStorage.setItem(
  "user",
  JSON.stringify({
    email: data.email,
    is_admin: data.is_admin
  })
);
localStorage.setItem("token", data.token);

// update stores
isLoggedIn.set(true);
isAdmin.set(data.is_admin === true);
userEmail.set(data.email);   // ✅ THIS IS CRITICAL



      alert("Login successful 🎉");
      dispatch("login-success");
      dispatch("close");

    } catch (err) {
      console.error(err);
      alert("Server error");
    }
  }
</script>

<button
  class="overlay"
  aria-label="Close login modal"
  on:click={() => dispatch('close')}>
</button>

<div class="modal">
  <button class="close" on:click={() => dispatch('close')}>✕</button>

  <h1>🌿 Login</h1>

  <input placeholder="Email" bind:value={email} />
  <input type="password" placeholder="Password" bind:value={password} />

  <button on:click={login}>Login</button>

  <p>
    Don’t have an account?
    <button
      class="link-btn"
      on:click={() => dispatch('switch')}>
      Register
    </button>
  </p>
</div>


<style>
/* SAME styles as register */

.overlay {
  position: fixed;
  inset: 0;
  background: rgba(0,0,0,0.45);
  backdrop-filter: blur(4px);
  z-index: 1000;
}

.modal {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: 380px;
  background: white;
  padding: 30px;
  border-radius: 14px;
  z-index: 1001;
  box-shadow: 0 25px 60px rgba(0,0,0,0.25);
}

.close {
  position: absolute;
  top: 12px;
  right: 14px;
  background: none;
  border: none;
  font-size: 18px;
  cursor: pointer;
}

h1 {
  margin-bottom: 20px;
  color: #2f6b2f;
  text-align: center;
}



input {
  padding: 12px;
  margin-bottom: 14px;
  border-radius: 6px;
  border: 1px solid #ccc;
}

button {
  background: #2f6b2f;
  color: white;
  border: none;
  padding: 12px;
  border-radius: 8px;
  font-size: 16px;
  cursor: pointer;
}

button:hover {
  background: #245524;
}

p {
  margin-top: 16px;
  text-align: center;
}


.overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.5);
  border: none;
  cursor: pointer;
}
.link-btn {
  background: none;
  border: none;
  color: #2f6b2f;
  font-weight: bold;
  cursor: pointer;
  padding: 0;
}

</style>
