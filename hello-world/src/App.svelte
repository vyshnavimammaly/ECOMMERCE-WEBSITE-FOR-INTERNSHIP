<script>
  import { onMount } from 'svelte';
  import Register from './register.svelte';
  import Login from './login.svelte';
  import AdminDashboard from "./AdminDashboard.svelte";
  import { cart } from './store/cart';
  import { isLoggedIn, purchaseHistory, isAdmin, userEmail } from './store/userStore';

  

let showAdmin = false;
  

  let showCart = false; 

  let showRegister = false;
  let showLogin = false;
  let showOrders = false;
  let selectedCategory = "all";
  let selectedPrice = "all";
  



let plants = [];

onMount(async () => {
  try {
    const res = await fetch("http://127.0.0.1:3000/products");
    plants = await res.json();
    console.log("Loaded products:", plants);
  } catch (err) {
    console.error("Failed to fetch products:", err);
  }

  
  const storedUser = localStorage.getItem("user");
  const token = localStorage.getItem("token");
  if (storedUser && token) {
    try {
      const user = JSON.parse(storedUser);
      isLoggedIn.set(true);
      isAdmin.set(user.is_admin === true);
      userEmail.set(user.email || "");
      await loadOrders();
    } catch (err) {
      console.error("Failed to parse stored user:", err);
      localStorage.removeItem("user");
localStorage.removeItem("token");

isLoggedIn.set(false);
isAdmin.set(false);
userEmail.set("");
orders = [];
showOrders = false;

    }
  }
});




  



  


  function openRegister() {
    showRegister = true;
    showLogin = false;
  }

  function openLogin() {
    showLogin = true;
    showRegister = false;
  }


  
const priceRanges = [
  { label: "All", value: "all" },
  { label: "₹0 – ₹100", value: "0-100" },
  { label: "₹100 – ₹200", value: "100-200" },
  { label: "₹200 – ₹300", value: "200-300" },
  { label: "₹300+", value: "300+" }
];

function priceMatch(price) {
  price = Number(price); // make sure it's a number

  switch(selectedPrice) {
    case "all":
      return true;
    case "0-100":
      return price >= 0 && price <= 100;
    case "100-200":
      return price > 100 && price <= 200;
    case "200-300":
      return price > 200 && price <= 300;
    case "300+":
      return price > 300;
    default:
      return true;
  }
}



$: filteredPlants = plants.filter(
  p => (selectedCategory === "all" || p.category === selectedCategory) && priceMatch(p.price)
);



  function addToCart(plant) {
  cart.update(items => {
    const existing = items.find(i => i.id === plant.id);

    if (existing) {
      return items.map(i =>
        i.id === plant.id ? { ...i, qty: i.qty + 1 } : i
      );
    }

    return [...items, { ...plant, qty: 1 }];
  });

  showCart = true; // flip to cart
}


  function increase(id) {
  cart.update(items =>
    items.map(i =>
      i.id === id ? { ...i, qty: i.qty + 1 } : i
    )
  );
}

function decrease(id) {
  cart.update(items =>
    items
      .map(i =>
        i.id === id ? { ...i, qty: i.qty - 1 } : i
      )
      .filter(i => i.qty > 0)
  );
}

// ✅ TOTAL PRICE (reactive)
$: totalPrice = $cart.reduce(
  (sum, item) => sum + item.price * item.qty,
  0
);

async function buyNow() {
    
    const email = $userEmail; 
    const token = localStorage.getItem("token");

    if (!$isLoggedIn || !email || !token) {
      alert("Please login to continue");
      return;
    }

    if ($cart.length === 0) {
      alert("Your cart is empty 🌱 Add some plants before buying.");
      return;
    }

    const total = $cart.reduce((sum, item) => sum + item.price * item.qty, 0);

    const order = {
      email,
      items: JSON.stringify($cart),
      total
    };

    const res = await fetch("http://127.0.0.1:3000/orders", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "Authorization": `Bearer ${token}` // important!
      },
      body: JSON.stringify(order)
    });

    if (res.ok) {
      alert(`🎉 Order placed successfully!\nTotal: ₹${total}`);
      cart.set([]);
    } else {
      const text = await res.text();
      alert("Failed to place order: " + text);
    }
  }

async function loadOrders() {
  const email = $userEmail;   // ✅ FIX HERE

  if (!email) {
    console.warn("No user email, cannot load orders");
    return;
  }

  try {
    const res = await fetch(`http://127.0.0.1:3000/orders/${email}`);

    if (!res.ok) {
      const text = await res.text();
      console.error("Failed to load orders:", text);
      return;
    }

    orders = await res.json();
    console.log("Orders loaded:", orders);
  } catch (err) {
    console.error("Error loading orders:", err);
  }
}



let orders = [];

async function loadProducts() {
  let url = "http://127.0.0.1:3000/products?";
  let params = [];

  if (selectedCategory !== "all") {
    params.push(`category=${selectedCategory}`);
  }

  if (selectedPrice === "0-100") {
    params.push("price__gte=0&price__lte=99");
  }
  if (selectedPrice === "100-200") {
    params.push("price__gte=100&price__lte=199");
  }
  if (selectedPrice === "200-300") {
    params.push("price__gte=200&price__lte=299");
  }
  if (selectedPrice === "300+") {
    params.push("price__gte=300");
  }

  const res = await fetch(url + params.join("&"));
  plants = await res.json();
}

$: if (selectedCategory || selectedPrice) {
    loadProducts();
}
async function reloadProducts() {
  const res = await fetch("http://127.0.0.1:3000/products");
  plants = await res.json();
}





</script>



<!-- NAVBAR -->
<nav class="navbar">
  <div class="logo">🌱 Plant Store</div>

  <div class="nav-links">
    <a href="#home">Home</a>

    <button on:click={() => showCart = !showCart}>
      🛒 Cart ({$cart.reduce((t, i) => t + i.qty, 0)})
    </button>

    {#if $isLoggedIn}
      <button on:click={async () => {
        await loadOrders();
        showOrders = true;
      }}>
        My Orders
      </button>
      {#if $isAdmin}
  <button on:click={() => showAdmin = !showAdmin}>
    🛠 Admin Panel
  </button>
{/if}


      <button on:click={() => {
        isLoggedIn.set(false);
        localStorage.clear();
        orders = [];
        showOrders = false;
      }}>
        Logout
      </button>
    {:else}
      <button class="link-btn" on:click={openLogin}>Login</button>
<button class="link-btn" on:click={openRegister}>Register</button>

    {/if}

    
  </div>
</nav>


{#if showRegister}
  <Register bind:showRegister switchToLogin={openLogin} />
{/if}

{#if showLogin}
  <Login
  on:close={() => showLogin = false}
  on:switch={() => openRegister()}
  on:login-success={async () => {
    isLoggedIn.set(true);
    await loadOrders();   // ⭐ THIS MAKES HISTORY PERSIST
  }}
/>

{/if}



{#if showAdmin}
  <AdminDashboard on:close={() => {
    showAdmin = false;
    reloadProducts(); 
  }} />
{/if}



<!-- HERO SECTION -->
<section class="hero" id="home">
  <h1>Welcome to Plant Store</h1>
  <p>Find the Perfect Green for Your Home</p>

  <div class="categories">
  <button class="category-btn" on:click={() => selectedCategory = "all"}>🌱 All</button>
<button class="category-btn" on:click={() => selectedCategory = "outdoor"}>🌳 Outdoor</button>
<button class="category-btn" on:click={() => selectedCategory = "indoor"}> 🌿 Indoor </button>
<button class="category-btn" on:click={() => selectedCategory = "flowering"}>🌸 Flowering</button>
<button class="category-btn" on:click={() => selectedCategory = "seeds_pots"}>🪴 Seeds & Pots</button>


</div>


<div class="price-buttons">
  {#each priceRanges as range}
    <button
      class:selected={selectedPrice === range.value}
      on:click={() => selectedPrice = range.value}
    >
      {range.label}
    </button>
  {/each}
</div>



</section>

<!-- FEATURED PLANTS -->
<section class="featured">
  <h2>{showCart ? "Your Cart" : "Featured Plants"}</h2>

  <div class="flip-container" class:flipped={showCart}>

    <div class="flipper">

      <!-- FRONT SIDE (PRODUCTS) -->
      <div class="front">
        <div class="plant-grid">
          {#each filteredPlants as plant}



            <div class="card">
              <img
  src={
    plant.image.startsWith("uploads/") || plant.image.startsWith("images/")
      ? `http://127.0.0.1:3000/${plant.image}`
      : `http://127.0.0.1:3000/uploads/${plant.image}`
  }
  alt={plant.name}
/>



              <h3>{plant.name}</h3>
              <p>₹{plant.price}</p>
              <button on:click={() => addToCart(plant)}>
                Add to Cart
              </button>
            </div>
          {/each}
        </div>
      </div>

      <!-- BACK SIDE (CART) -->
      <div class="back">
        {#if $cart.length === 0}
          <p>Your cart is empty 🌱</p>
        {:else}
          {#each $cart as item}
            <div class="cart-row">
              <span>{item.name}</span>

              <div class="qty">
                <button on:click={() => decrease(item.id)}>-</button>
                <span>{item.qty}</span>
                <button on:click={() => increase(item.id)}>+</button>
              </div>
            </div>
          {/each}
          {#if $cart.length > 0}
  <div class="total">
    <strong>Total:</strong> ₹{totalPrice}
  </div>

  <button class="buy-btn" on:click={buyNow}>
    🛒 Buy Now
  </button>
{/if}

        {/if}

        <button class="back-btn" on:click={() => showCart = false}>
          ⬅ Back to Products
        </button>
      </div>

    </div>
  </div>
</section>
{#if showOrders}
  <div class="orders-modal">
    <div class="orders-container">
      <h2>🧾 My Orders</h2>

      {#if orders.length === 0}
        <p>No orders yet</p>
      {:else}
        <div class="orders-list">
          {#each orders as order}
            <div class="order-card">
              <p><strong>Date:</strong> {
  new Date(order.created_at).toLocaleString('en-IN', {
    timeZone: 'Asia/Kolkata',
    hour12: true,
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  })
}</p>

              <p><strong>Total:</strong> ₹{order.total}</p>

              <ul>
                {#each JSON.parse(order.items) as item}
                  <li>{item.name} × {item.qty}</li>
                {/each}
              </ul>
            </div>
          {/each}
        </div>
      {/if}

      <button class="close-btn" on:click={() => showOrders = false}>Close</button>
    </div>
  </div>
{/if}




<style>
  :global(body) {
  margin: 0;
  font-family: Arial, sans-serif;
}


  /* NAVBAR */
.navbar {
  background: linear-gradient(90deg, #2f6b2f, #3f8f3f);
  padding: 14px 40px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.logo {
  font-size: 20px;
  font-weight: bold;
  color: #fff;
}

/* NAV LINKS */
.nav-links {
  display: flex;
  align-items: center;
  gap: 25px;
}

.nav-links a {
  color: #eaf5ea;
  text-decoration: none;
  font-size: 15px;
  font-weight: 500;
  position: relative;
  padding-bottom: 4px;
  transition: color 0.3s ease;
}

/* Underline hover animation */
.nav-links a::after {
  content: "";
  position: absolute;
  left: 0;
  bottom: 0;
  width: 0%;
  height: 2px;
  background: #ffffff;
  transition: width 0.3s ease;
}

.nav-links a:hover {
  color: #ffffff;
}

.nav-links a:hover::after {
  width: 100%;
}


  .hero {
  background: radial-gradient(circle at top, #f6fbf6, #eef5ee);
  padding: 90px 20px;
  text-align: center;
  position: relative;
  overflow: hidden;
}

/* subtle decorative shapes */
.hero::before,
.hero::after {
  content: "";
  position: absolute;
  width: 260px;
  height: 260px;
  background: rgba(47, 107, 47, 0.08);
  border-radius: 50%;
}

.hero::before {
  top: -80px;
  left: -80px;
}

.hero::after {
  bottom: -80px;
  right: -80px;
}

.hero h1 {
  font-size: 44px;
  font-weight: 800;
  color: #2f6b2f;
  margin-bottom: 12px;
  letter-spacing: 0.5px;
}

.hero p {
  font-size: 18px;
  color: #555;
  margin-bottom: 35px;
}


.categories {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 18px;
}





.featured {
  padding: 80px 30px;
  background: linear-gradient(#ffffff, #f7faf7);
  text-align: center;
}

.featured h2 {
  font-size: 32px;
  font-weight: 800;
  color: #2f6b2f;
  margin-bottom: 40px;
  position: relative;
}

/* underline accent */
.featured h2::after {
  content: "";
  width: 80px;
  height: 4px;
  background: #2f6b2f;
  display: block;
  margin: 10px auto 0;
  border-radius: 5px;
}

  .plant-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 20px;
    margin-top: 30px;
  }

  .plant-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  gap: 30px;
}

.card {
  background: white;
  border-radius: 18px;
  padding: 18px;
  box-shadow: 0 10px 25px rgba(0,0,0,0.08);
  transition: all 0.35s ease;
  position: relative;
}

.card:hover {
  transform: translateY(-10px);
  box-shadow: 0 20px 45px rgba(0,0,0,0.15);
}

.card img {
  width: 100%;
  height: 190px;
  object-fit: cover;
  border-radius: 14px;
}

.card h3 {
  margin: 14px 0 6px;
  font-size: 18px;
  font-weight: 700;
  color: #2f6b2f;
}

.card p {
  font-size: 16px;
  font-weight: 600;
  color: #444;
}

.card button {
  margin-top: 12px;
  background: linear-gradient(135deg, #2f6b2f, #3f8f3f);
  color: white;
  border: none;
  padding: 12px;
  width: 100%;
  border-radius: 10px;
  font-size: 15px;
  font-weight: bold;
  cursor: pointer;
  transition: all 0.3s ease;
}

.card button:hover {
  background: linear-gradient(135deg, #3f8f3f, #2f6b2f);
  transform: scale(1.02);
}


 

.flip-container {
  perspective: 1200px;
}

.flipper {
  position: relative;
  transition: transform 0.7s;
  transform-style: preserve-3d;
}

.flipped .flipper {
  transform: rotateY(180deg);
}

.front,
.back {
  backface-visibility: hidden;
}

.back {
  transform: rotateY(180deg);
}

.cart-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 14px;
  background: white;
  margin-bottom: 12px;
  border-radius: 10px;
  box-shadow: 0 6px 14px rgba(0,0,0,0.08);
}

.qty {
  display: flex;
  gap: 10px;
  align-items: center;
}

.qty button {
  padding: 4px 10px;
  border-radius: 6px;
  border: none;
  background: #2f6b2f;
  color: white;
  cursor: pointer;
}

.back-btn {
  margin-top: 20px;
  width: 100%;
  padding: 12px;
  border-radius: 10px;
  border: none;
  background: #2f6b2f;
  color: white;
  cursor: pointer;
}

.total {
  margin-top: 20px;
  font-size: 20px;
  font-weight: bold;
  color: #2f6b2f;
  text-align: right;
}

.buy-btn {
  margin-top: 15px;
  width: 100%;
  padding: 14px;
  border-radius: 12px;
  border: none;
  background: linear-gradient(135deg, #ff9800, #ff5722);
  color: white;
  font-size: 17px;
  font-weight: bold;
  cursor: pointer;
}

.buy-btn:hover {
  transform: scale(1.02);
}

.orders-modal {
  position: fixed;
  inset: 0;
  background: rgba(0,0,0,0.5);
  display: flex;
  justify-content: center;
  align-items: center;
}

.order-card {
  background: white;
  padding: 16px;
  border-radius: 10px;
  margin-bottom: 12px;
}




.price-buttons {
  display: flex;
  justify-content: center;
  gap: 12px;
  margin-top: 25px;
  flex-wrap: wrap;
}

.price-buttons button {
  padding: 8px 16px;
  border-radius: 20px;
  border: 2px solid #2f6b2f;
  background: white;
  color: #2f6b2f;
  font-weight: bold;
  cursor: pointer;
}

.price-buttons button.selected {
  background: #2f6b2f;
  color: white;
}

.link-btn {
  background: none;
  border: none;
  color: #eaf5ea;
  font-size: 15px;
  cursor: pointer;
}
.category-btn {
  background: white;
  border: none;
  padding: 14px 22px;
  border-radius: 30px;
  font-weight: 600;
  cursor: pointer;
}
.orders-modal {
  position: fixed;
  inset: 0;
  background: rgba(0,0,0,0.5);
  display: flex;
  justify-content: center;
  align-items: center;
  padding: 20px;
}

.orders-container {
  background: white;
  border-radius: 12px;
  padding: 20px;
  max-width: 90%;
  max-height: 80%;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  gap: 15px;
}

.orders-list {
  display: flex;
  gap: 16px;
  overflow-x: auto;
  padding-bottom: 10px;
  scrollbar-width: thin;
}

.orders-list::-webkit-scrollbar {
  height: 6px;
}

.orders-list::-webkit-scrollbar-thumb {
  background: #2f6b2f;
  border-radius: 3px;
}

.order-card {
  min-width: 220px;
  background: #f9f9f9;
  padding: 16px;
  border-radius: 12px;
  flex-shrink: 0;
  box-shadow: 0 5px 15px rgba(0,0,0,0.1);
}

.order-card ul {
  padding-left: 18px;
  margin: 6px 0 0 0;
}

.close-btn {
  align-self: center;
  padding: 10px 18px;
  border-radius: 10px;
  border: none;
  background: #2f6b2f;
  color: white;
  font-weight: bold;
  cursor: pointer;
  margin-top: 10px;
}







</style>
