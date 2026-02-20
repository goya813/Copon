const { invoke } = window.__TAURI__.core;
const { getCurrentWebviewWindow } = window.__TAURI__.webviewWindow;

let selectedIndex = -1;
let historyItems = [];
let searchDebounceTimer = null;

const searchInput = document.getElementById("search-input");
const historyList = document.getElementById("history-list");
const emptyState = document.getElementById("empty-state");

// --- Rendering ---

function formatRelativeTime(timestamp) {
  const now = Date.now();
  const date = new Date(timestamp);
  const diffMs = now - date.getTime();
  const diffSec = Math.floor(diffMs / 1000);
  const diffMin = Math.floor(diffSec / 60);
  const diffHour = Math.floor(diffMin / 60);
  const diffDay = Math.floor(diffHour / 24);

  if (diffSec < 10) return "たった今";
  if (diffSec < 60) return `${diffSec}秒前`;
  if (diffMin < 60) return `${diffMin}分前`;
  if (diffHour < 24) return `${diffHour}時間前`;
  if (diffDay === 1) return "昨日";
  if (diffDay < 7) return `${diffDay}日前`;
  return date.toLocaleDateString("ja-JP", { month: "short", day: "numeric" });
}

function escapeHtml(text) {
  const div = document.createElement("div");
  div.textContent = text;
  return div.innerHTML;
}

function renderList(items) {
  historyItems = items;

  if (items.length === 0) {
    historyList.style.display = "none";
    emptyState.style.display = "flex";
    historyList.innerHTML = "";
    return;
  }

  historyList.style.display = "block";
  emptyState.style.display = "none";

  historyList.innerHTML = items
    .map((item, index) => {
      const selectedClass = index === selectedIndex ? " selected" : "";
      const timeStr = formatRelativeTime(item.timestamp);
      const appName = item.app_name || item.source_app;
      const appHtml = appName
        ? `<span class="history-item-app">${escapeHtml(appName)}</span>`
        : "";

      return `
        <div class="history-item${selectedClass}" data-index="${index}" data-id="${item.id}">
          <div class="history-item-content">
            <div class="history-item-text">${escapeHtml(item.content)}</div>
            <div class="history-item-meta">
              <span class="history-item-time">${timeStr}</span>
              ${appHtml}
            </div>
          </div>
          <button class="delete-btn" data-id="${item.id}" title="削除">
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none">
              <path d="M1 1L9 9M9 1L1 9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
            </svg>
          </button>
        </div>
      `;
    })
    .join("");

  scrollSelectedIntoView();
}

function scrollSelectedIntoView() {
  if (selectedIndex < 0) return;
  const selected = historyList.querySelector(".history-item.selected");
  if (selected) {
    selected.scrollIntoView({ block: "nearest" });
  }
}

function updateSelection(newIndex) {
  if (historyItems.length === 0) return;

  // Clamp index
  if (newIndex < 0) newIndex = 0;
  if (newIndex >= historyItems.length) newIndex = historyItems.length - 1;

  // Remove old selection
  const oldSelected = historyList.querySelector(".history-item.selected");
  if (oldSelected) oldSelected.classList.remove("selected");

  selectedIndex = newIndex;

  // Apply new selection
  const newSelected = historyList.querySelector(
    `.history-item[data-index="${selectedIndex}"]`
  );
  if (newSelected) {
    newSelected.classList.add("selected");
    newSelected.scrollIntoView({ block: "nearest" });
  }
}

// --- Data Loading ---

async function loadHistory() {
  try {
    const items = await invoke("get_clipboard_history");
    selectedIndex = items.length > 0 ? 0 : -1;
    renderList(items);
  } catch (e) {
    console.error("Failed to load clipboard history:", e);
    renderList([]);
  }
}

async function searchHistory(query) {
  try {
    const items = await invoke("search_history", { query });
    selectedIndex = items.length > 0 ? 0 : -1;
    renderList(items);
  } catch (e) {
    console.error("Failed to search history:", e);
    renderList([]);
  }
}

// --- Actions ---

async function pasteEntry(id) {
  try {
    await invoke("paste_entry", { id });
  } catch (e) {
    console.error("Failed to paste entry:", e);
  }
}

async function deleteEntry(id) {
  try {
    await invoke("delete_entry", { id });
    // Reload after delete
    const query = searchInput.value.trim();
    if (query) {
      await searchHistory(query);
    } else {
      await loadHistory();
    }
  } catch (e) {
    console.error("Failed to delete entry:", e);
  }
}

// --- Event Handlers ---

// Search input with debounce
searchInput.addEventListener("input", () => {
  clearTimeout(searchDebounceTimer);
  const query = searchInput.value.trim();

  searchDebounceTimer = setTimeout(() => {
    if (query) {
      searchHistory(query);
    } else {
      loadHistory();
    }
  }, 300);
});

// Click on history item
historyList.addEventListener("click", (e) => {
  // Check if delete button was clicked
  const deleteBtn = e.target.closest(".delete-btn");
  if (deleteBtn) {
    e.stopPropagation();
    const id = parseInt(deleteBtn.dataset.id, 10);
    deleteEntry(id);
    return;
  }

  // Otherwise, paste the item
  const item = e.target.closest(".history-item");
  if (item) {
    const id = parseInt(item.dataset.id, 10);
    pasteEntry(id);
  }
});

// Keyboard navigation
document.addEventListener("keydown", (e) => {
  if (e.isComposing || e.keyCode === 229) return;
  switch (e.key) {
    case "ArrowDown":
      e.preventDefault();
      updateSelection(selectedIndex + 1);
      break;

    case "ArrowUp":
      e.preventDefault();
      updateSelection(selectedIndex - 1);
      break;

    case "n":
      if (e.ctrlKey) {
        e.preventDefault();
        updateSelection(selectedIndex + 1);
      }
      break;

    case "p":
      if (e.ctrlKey) {
        e.preventDefault();
        updateSelection(selectedIndex - 1);
      }
      break;

    case "a":
      if (e.ctrlKey && !isSearchFocused()) {
        e.preventDefault();
        updateSelection(0);
      }
      break;

    case "e":
      if (e.ctrlKey && !isSearchFocused()) {
        e.preventDefault();
        updateSelection(historyItems.length - 1);
      }
      break;

    case "Enter":
      e.preventDefault();
      if (selectedIndex >= 0 && selectedIndex < historyItems.length) {
        pasteEntry(historyItems[selectedIndex].id);
      }
      break;

    case "Escape":
      e.preventDefault();
      const appWindow = getCurrentWebviewWindow();
      appWindow.hide();
      break;

    case "/":
      if (!isSearchFocused()) {
        e.preventDefault();
        searchInput.focus();
      }
      break;

    case "k":
      if (e.metaKey) {
        e.preventDefault();
        searchInput.focus();
        searchInput.select();
      }
      break;

    case "Backspace":
    case "Delete":
      if (!isSearchFocused() && selectedIndex >= 0 && selectedIndex < historyItems.length) {
        e.preventDefault();
        deleteEntry(historyItems[selectedIndex].id);
      }
      break;
  }
});

function isSearchFocused() {
  return document.activeElement === searchInput;
}

// Prevent arrow keys from moving cursor in search while navigating list
searchInput.addEventListener("keydown", (e) => {
  if (e.isComposing || e.keyCode === 229) return;
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    if (e.key === "ArrowDown") {
      updateSelection(selectedIndex + 1);
    } else {
      updateSelection(selectedIndex - 1);
    }
  }
  if (e.key === "Enter") {
    e.preventDefault();
    if (selectedIndex >= 0 && selectedIndex < historyItems.length) {
      pasteEntry(historyItems[selectedIndex].id);
    }
  }
  if (e.key === "Escape") {
    e.preventDefault();
    const appWindow = getCurrentWebviewWindow();
    appWindow.hide();
  }
});

// Refresh data when window becomes visible
document.addEventListener("visibilitychange", () => {
  if (!document.hidden) {
    const query = searchInput.value.trim();
    if (query) {
      searchHistory(query);
    } else {
      loadHistory();
    }
    // Focus search input on show
    searchInput.focus();
  }
});

// Also listen for Tauri window focus event
async function setupWindowListeners() {
  try {
    const appWindow = getCurrentWebviewWindow();
    await appWindow.onFocusChanged(({ payload: focused }) => {
      if (focused) {
        const query = searchInput.value.trim();
        if (query) {
          searchHistory(query);
        } else {
          loadHistory();
        }
        searchInput.focus();
      }
    });
  } catch (e) {
    // Window event listener not available, fall back to visibilitychange only
    console.warn("Could not set up window focus listener:", e);
  }
}

// --- Initialization ---
loadHistory();
searchInput.focus();
setupWindowListeners();
