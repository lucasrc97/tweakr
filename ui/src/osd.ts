// On-screen notice window: shows the text sent by the backend.
import { listen } from "@tauri-apps/api/event";
import "./osd.css";

const box = document.getElementById("osd")!;
const text = document.getElementById("text")!;

listen<{ text: string; tone: "muted" | "live" | "info"; lang: string }>("osd", (e) => {
  document.documentElement.lang = e.payload.lang;
  text.textContent = e.payload.text;
  box.className = e.payload.tone;
  box.classList.remove("pop");
  void box.offsetWidth; // restart the animation
  box.classList.add("pop");
});
