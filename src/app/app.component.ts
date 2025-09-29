import {Component, inject} from "@angular/core";
import { RouterOutlet } from "@angular/router";
import { invoke } from "@tauri-apps/api/core";
import {CanvasComponent} from "../components/canvas/canvas.component";
import {SceneComponent} from "../components/scene/scene.component";

@Component({
  selector: "app-root",
  imports: [RouterOutlet, CanvasComponent, SceneComponent],
  templateUrl: "./app.component.html",
  styleUrl: "./app.component.css",
})
export class AppComponent {
  greetingMessage = "";

  greet(event: SubmitEvent, name: string): void {
    event.preventDefault();

    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    invoke<string>("greet", { name }).then((text) => {
      this.greetingMessage = text;
    });
  }
}
