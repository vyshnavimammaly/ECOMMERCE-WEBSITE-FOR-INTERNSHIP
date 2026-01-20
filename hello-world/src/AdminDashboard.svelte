<script>
  import { onMount } from "svelte";
  import { isAdmin } from "./store/userStore";

  const getToken = () => localStorage.getItem("token");

  let products = [];
  let orders = [];
  let showOrders = false;


  // --- FORM FIELDS ---
  let name = "";
  let price = "";
  let category = "";
  let imageFile = null;
  let previewUrl = null;

  let editingId = null;
  let editingProduct = null;
  let searchQuery = "";

  // --- FILTERS ---
  let filterCategory = "";
  let minPrice = "";
  let maxPrice = "";
  let sortOrder = ""; // "" | "asc" | "desc"

  $: filteredProducts = products
    .filter(p => {
      const matchesSearch = p.name.toLowerCase().includes(searchQuery.toLowerCase());
      const matchesCategory = filterCategory ? p.category === filterCategory : true;
      const matchesMinPrice = minPrice ? p.price >= parseFloat(minPrice) : true;
      const matchesMaxPrice = maxPrice ? p.price <= parseFloat(maxPrice) : true;
      return matchesSearch && matchesCategory && matchesMinPrice && matchesMaxPrice;
    })
    .sort((a, b) => {
      if (sortOrder === "asc") return a.price - b.price;
      if (sortOrder === "desc") return b.price - a.price;
      return 0;
    });

  let showAddModal = false;
  const categories = ["indoor", "flowering", "seeds_pots", "succulent"];
  let nameSuggestions = [];

  function resetForm() {
    name = "";
    price = "";
    category = "";
    imageFile = null;
    previewUrl = null;
    nameSuggestions = [];
    editingId = null;
    editingProduct = null;
  }

  function handleImageChange(e) {
    imageFile = e.target.files[0];
    if (previewUrl) URL.revokeObjectURL(previewUrl);
    previewUrl = imageFile ? URL.createObjectURL(imageFile) : null;
  }

  function filterNameSuggestions() {
    const query = name.toLowerCase();
    nameSuggestions = products
      .map(p => p.name)
      .filter(n => n.toLowerCase().includes(query));
  }

  function editProduct(p) {
    editingId = p.id;
    editingProduct = p;
    name = p.name;
    price = p.price;
    category = p.category;
    imageFile = null;
    previewUrl = null;
    showAddModal = true;
  }

  async function loadProducts() {
    const res = await fetch("http://127.0.0.1:3000/products");
    products = await res.json();
  }

  async function addOrUpdateProduct() {
    const token = getToken();
    if (!token) { alert("Admin login required"); return; }

    const formData = new FormData();
    formData.append("name", name);
    formData.append("price", price.toString()); // always string
    formData.append("category", category);
    if (imageFile) formData.append("image", imageFile);

    const url = editingId 
      ? `http://127.0.0.1:3000/admin/products/${editingId}` 
      : "http://127.0.0.1:3000/admin/products";
    const method = editingId ? "PUT" : "POST";

    try {
      const res = await fetch(url, {
        method,
        headers: { Authorization: `Bearer ${token}` },
        body: formData
      });

      if (!res.ok) {
        const text = await res.text();
        alert((editingId ? "Update" : "Add") + " failed: " + text);
        return;
      }

      alert(`✅ Product ${editingId ? "updated" : "added"}`);
      resetForm();
      showAddModal = false;
      await loadProducts();
    } catch (err) {
      alert("Network or server error: " + err);
    }
  }

  async function deleteProduct(id) {
    const token = getToken();
    if (!token) { alert("Admin login required"); return; }

    const res = await fetch(`http://127.0.0.1:3000/admin/products/${id}`, {
      method: "DELETE",
      headers: { Authorization: `Bearer ${token}` }
    });

    if (!res.ok) {
      const text = await res.text();
      alert("Delete failed: " + text);
      return;
    }

    alert("🗑 Product deleted");
    await loadProducts();
  }

  async function loadOrders() {
    const token = getToken();
    if (!token) return;

    const res = await fetch("http://127.0.0.1:3000/admin/orders", {
      headers: { Authorization: `Bearer ${token}` }
    });
    orders = await res.json();
  }

  async function updateStatus(id, status) {
    const token = getToken();
    if (!token) return;

    await fetch(`http://127.0.0.1:3000/admin/orders/${id}/status`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${token}`
      },
      body: JSON.stringify({ status })
    });

    await loadOrders();
  }

  onMount(() => {
    loadProducts();
    loadOrders();
  });
</script>

{#if $isAdmin}
<h2>🛠 Admin Dashboard</h2>

<div class="dashboard-header">
  <input type="text" placeholder="🔍 Search Products" bind:value={searchQuery} class="search-input" />
  
  <select bind:value={filterCategory} class="filter-select">
    <option value="">All Categories</option>
    {#each categories as c}
      <option value={c}>{c}</option>
    {/each}
  </select>

  <input type="number" placeholder="Min Price" bind:value={minPrice} class="price-input" />
  <input type="number" placeholder="Max Price" bind:value={maxPrice} class="price-input" />

  <select bind:value={sortOrder} class="sort-select">
    <option value="">Sort by Price</option>
    <option value="asc">Price: Low → High</option>
    <option value="desc">Price: High → Low</option>
  </select>

  <button on:click={() => { showAddModal = true; resetForm(); }} class="add-btn">➕ Add Product</button>
  <button on:click={() => {
    searchQuery = "";
    filterCategory = "";
    minPrice = "";
    maxPrice = "";
    sortOrder = "";
  }} class="reset-btn">♻️ Reset Filters</button>

  <button
  class="orders-btn"
  on:click={() => showOrders = !showOrders}
>
  📦 Orders
</button>

</div>

{#if showAddModal}
  <div
  class="modal-backdrop"
  role="button"
  tabindex="0"
  on:click={() => {
    showAddModal = false;
    resetForm();
  }}
  on:keydown={(e) => e.key === "Enter" && (showAddModal = false, resetForm())}
/>


  <div
  class="modal"
  role="dialog"
  aria-modal="true"
 tabindex="-1"

  on:click|stopPropagation
  on:keydown={(e) =>
    e.key === "Escape" && (showAddModal = false, resetForm())
  }
>

    <h3>{editingId ? "Edit Product" : "Add New Product"}</h3>

    <!-- NAME -->
    <input
      placeholder="Name"
      bind:value={name}
      on:input={filterNameSuggestions}
      autocomplete="off"
    />

    {#if nameSuggestions.length}
      <ul class="suggestions">
        {#each nameSuggestions as suggestion}
          <li>
  <button
    type="button"
    on:click={() => {
      name = suggestion;
      nameSuggestions = [];
    }}
  >
    {suggestion}
  </button>
</li>

        {/each}
      </ul>
    {/if}

    <!-- PRICE -->
    <input
      placeholder="Price"
      type="number"
      step="0.01"
      min="0"
      bind:value={price}
    />

    <!-- CATEGORY -->
    <select bind:value={category}>
      <option value="">Select Category</option>
      {#each categories as c}
        <option value={c}>{c}</option>
      {/each}
    </select>

    <!-- IMAGE -->
    <input type="file" accept="image/*" on:change={handleImageChange} />

    {#if previewUrl}
      <img src={previewUrl} width="100" alt="Preview" />
    {:else if editingProduct && editingProduct.image}
      <img
        src={`http://127.0.0.1:3000/${editingProduct.image}`}
        width="100"
        alt={editingProduct.name}
      />
    {/if}

    <!-- ACTIONS -->
    <div class="modal-actions">
      <button
        on:click={addOrUpdateProduct}
        disabled={!name || !price || !category}
      >
        {editingId ? "✏️ Update" : "➕ Add"}
      </button>

      <button
        type="button"
        on:click={() => {
          showAddModal = false;
          resetForm();
        }}
      >
        ❌ Cancel
      </button>
    </div>
  </div>
{/if}

<h3>🛒 Products</h3>
<table>
  <tr>
    <th>Name</th>
    <th>Price</th>
    <th>Category</th>
    <th>Image</th>
    <th>Action</th>
  </tr>

  {#each filteredProducts as p}
    <tr>
      <td>{p.name}</td>
      <td>₹{p.price}</td>
      <td>{p.category}</td>
      <td>
        {#if p.image}
          <img src={`http://127.0.0.1:3000/${p.image}`} width="80" alt={p.name} />
        {/if}
      </td>
      <td>
        <button on:click={() => editProduct(p)}>✏️</button>
        <button on:click={() => deleteProduct(p.id)}>❌</button>
      </td>
    </tr>
  {/each}
</table>
<!-- ORDERS TABLE --> 
 {#if showOrders}
  <h3>📦 Orders</h3>

  <table>
    <tr>
      <th>Email</th>
      <th>Total</th>
      <th>Status</th>
      <th>Items</th>
      <th>Update</th>
    </tr>

    {#each orders as order}
      <tr>
        <td>{order.email}</td>
        <td>₹{order.total}</td>
        <td>{order.status}</td>
        <td>
          <ul>
            {#each JSON.parse(order.items) as item}
              <li>{item.name} × {item.qty}</li>
            {/each}
          </ul>
        </td>
        <td>
          <select
            bind:value={order.status}
            on:change={() => updateStatus(order.id, order.status)}
          >
            <option value="pending">Pending</option>
            <option value="shipped">Shipped</option>
            <option value="delivered">Delivered</option>
          </select>
        </td>
      </tr>
    {/each}
  </table>
{/if}

{:else}
<h3>🚫 Access Denied</h3>
{/if}


<style>
  .dashboard-header {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin-bottom: 12px;
  }

  .search-input, .filter-select, .price-input {
    padding: 6px 10px;
    border-radius: 4px;
    border: 1px solid #ccc;
  }

  .filter-select { width: 150px; }
  .price-input { width: 80px; }

  .add-btn {
    padding: 6px 12px;
    background: #4CAF50;
    color: white;
    border: none;
    cursor: pointer;
    border-radius: 4px;
  }

  .add-btn:hover { background: #45a049; }

  .modal-backdrop {
    position: fixed;
    top:0; left:0; right:0; bottom:0;
    background: rgba(0,0,0,0.5);
    z-index: 5;
  }

  .modal {
    position: fixed;
    top: 50%; left:50%;
    transform: translate(-50%, -50%);
    background: white;
    padding: 20px;
    border-radius: 8px;
    z-index: 10;
    width: 300px;
    box-shadow: 0 2px 10px rgba(0,0,0,0.3);
  }

  .modal input, .modal select {
    display: block;
    margin: 6px 0;
    width: 100%;
    padding: 6px;
  }

  .modal-actions {
    margin-top: 12px;
    display: flex;
    justify-content: space-between;
  }

  .suggestions {
    border: 1px solid #ccc;
    max-height: 80px;
    overflow-y: auto;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .suggestions li {
    padding: 4px;
    cursor: pointer;
  }

  .suggestions li:hover {
    background-color: #eee;
  }

  table {
    width: 100%;
    margin-top: 1rem;
    border-collapse: collapse;
  }

  th, td {
    padding: 8px;
    border-bottom: 1px solid #ddd;
  }

  button { margin-right: 6px; cursor: pointer; }

  .reset-btn {
    padding: 6px 10px;
    background: #f44336;
    color: white;
    border: none;
    border-radius: 4px;
    cursor: pointer;
  }

  .reset-btn:hover { background: #d32f2f; }


  .sort-select {
    padding: 6px 10px;
    border-radius: 4px;
    border: 1px solid #ccc;
    margin-left: 6px;
  }
  .orders-btn {
  padding: 6px 12px;
  background: #2196f3;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.orders-btn:hover {
  background: #1976d2;
}

</style>

