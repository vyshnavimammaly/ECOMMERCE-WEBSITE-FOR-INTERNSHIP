<script>
  export let showRegister;
  export let switchToLogin;

  let name = "";
  let email = "";
  let password = "";
  let confirmPassword = "";

  async function handleRegister() {
    if (password !== confirmPassword) {
      alert("Passwords do not match");
      return;
    }

    try {
      const res = await fetch("http://127.0.0.1:3000/register", {
        method: "POST",
        headers: {
          "Content-Type": "application/json"
        },
        body: JSON.stringify({
          username: name,
          email,
          password
        })
      });

      if (!res.ok) {
        const err = await res.text();
        alert("Register failed: " + err);
        return;
      }

      const data = await res.json();
alert(data.message);

      showRegister = false;
      switchToLogin();
    } catch (err) {
      alert("Server not reachable");
    }
  }
</script>




<!-- Overlay -->
<button
  class="overlay"
  aria-label="Close modal"
  on:click={() => showRegister = false}>
</button>

<!-- Modal -->
<div class="modal">
  <button class="close" on:click={() => showRegister = false}>✕</button>

  <h1>🌱 Register</h1>

  <form on:submit|preventDefault={handleRegister}>
    <input type="text" placeholder="Full Name" bind:value={name} required />
    <input type="email" placeholder="Email Address" bind:value={email} required />
    <input type="password" placeholder="Password" bind:value={password} required />
    <input type="password" placeholder="Confirm Password" bind:value={confirmPassword} required />

    <button type="submit">Register</button>
  </form>

  <p>
    Already have an account?
    <button class="link-btn" on:click={switchToLogin}>Login</button>


</div>

<style>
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

form {
  display: flex;
  flex-direction: column;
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
  background: rgba(0,0,0,0.5);
  border: none;
  cursor: pointer;
}
.link-btn {
  background: none;
  border: none;
  color: #2f6b2f;
  cursor: pointer;
  font-weight: bold;
}


</style>
