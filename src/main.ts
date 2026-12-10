import { getCurrentWindow } from "@tauri-apps/api/window";
import { mount } from "svelte";
import App from "./App.svelte";
import Capture from "./Capture.svelte";
import "./app.css";
import { estWindows } from "./lib/plateforme";

// Windows dessine sa propre barre de titre : pas de bandeau à réserver aux boutons de la fenêtre.
if (estWindows) document.documentElement.classList.add("windows");

// La même page sert la fenêtre principale et la petite fenêtre de capture rapide.
const Racine = getCurrentWindow().label === "capture" ? Capture : App;

export default mount(Racine, { target: document.getElementById("app")! });
