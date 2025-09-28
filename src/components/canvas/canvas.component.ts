import {AfterViewInit, Component, ElementRef, inject, OnChanges, SimpleChanges, ViewChild} from "@angular/core";
import {invoke} from "@tauri-apps/api/core";

@Component({
  selector: 'app-canvas',
  imports: [],
  templateUrl: './canvas.component.html',
  styleUrl: './canvas.component.css'
})
export class CanvasComponent implements AfterViewInit {
  @ViewChild('myCanvas') canvasRef!: ElementRef<HTMLCanvasElement>;
  canvas?: HTMLCanvasElement;
  ctx?: CanvasRenderingContext2D | null;

  SCALE_FACTOR = 5;
  points: Point[] = [];


  ngAfterViewInit() {
    this.canvas = this.canvasRef.nativeElement;
    this.ctx = this.canvas.getContext('2d');

    this.setCanvasDimensions();
  }

  setCanvasDimensions() {
    invoke<{width: number, height: number}>("get_grid", {}).then(canvasSize => {
      this.canvas!.width = canvasSize.width * this.SCALE_FACTOR;
      this.canvas!.height = canvasSize.height * this.SCALE_FACTOR;
    });
  }

  putPoint(event: SubmitEvent, coord: string): void {
    event.preventDefault();
    invoke<Point[]>("put_point_on_grid", { coord }).then((points) => {
      console.log('invoke', points);
      this.points = points;

      this.drawGrid();
    })
  }

  drawGrid(): void {
    this.points.forEach(point => {
      console.log(point);

      this.ctx!.fillStyle = 'red';
      this.ctx!.fillRect(point.x * this.SCALE_FACTOR, point.y * this.SCALE_FACTOR, this.SCALE_FACTOR, this.SCALE_FACTOR); // Draw a red square
    });
  }
}

export interface Point {
  x: number;
  y: number;
}