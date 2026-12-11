import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { QuickLookupWindow } from "./components/QuickLookupWindow";
import "./index.css";

const isQuickLookup = window.location.hash.startsWith("#/quick");

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    {isQuickLookup ? <QuickLookupWindow /> : <App />}
  </React.StrictMode>
);
