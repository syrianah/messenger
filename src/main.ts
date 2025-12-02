// Simple initialization script for Messenger wrapper
window.addEventListener("DOMContentLoaded", () => {
  // Hide loading indicator
  const loading = document.getElementById("loading");
  if (loading) {
    setTimeout(() => loading.remove(), 1000);
  }
  
  console.log("Messenger desktop app initialized");
});
