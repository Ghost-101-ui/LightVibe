import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./settings/App";
import { Overlay } from "./overlay/Overlay";
import "./styles.css";

const isOverlay = new URLSearchParams(window.location.search).get("window") === "overlay";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isOverlay ? <Overlay /> : <App />}</React.StrictMode>
);
