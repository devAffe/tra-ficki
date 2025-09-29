import {AfterViewInit, Component, ElementRef, inject, OnChanges, OnInit, SimpleChanges, ViewChild} from "@angular/core";
import {invoke} from "@tauri-apps/api/core";
import {listen} from "@tauri-apps/api/event";

@Component({
  selector: 'app-canvas',
  imports: [],
  templateUrl: './canvas.component.html',
  styleUrl: './canvas.component.css'
})
export class CanvasComponent implements AfterViewInit, OnInit {
  @ViewChild('myCanvas') canvasRef!: ElementRef<HTMLCanvasElement>;
  canvas?: HTMLCanvasElement;
  ctx?: CanvasRenderingContext2D | null;

  SCALE_FACTOR = 5;
  streets: Street[] = [];


  ngAfterViewInit() {
    this.canvas = this.canvasRef.nativeElement;
    this.ctx = this.canvas.getContext('2d');

    this.setCanvasDimensions();
  }

  ngOnInit() {
    // (async () => {
    //   const unlistenAgent = await listen('move_agent', (event) => {
    //     console.log('move agent', event);
    //   })
    // })();
  }

  setCanvasDimensions() {
    invoke<Grid>("get_grid", {}).then(grid => {
      console.log('grid', grid)

      this.canvas!.width = grid.width * this.SCALE_FACTOR;
      this.canvas!.height = grid.height * this.SCALE_FACTOR;

      this.streets = grid.streets;

      this.clearCanvas();
      this.drawStreets();
    });
  }

  clearCanvas() {
    this.ctx!.fillStyle = '#fff';
    this.ctx!.fillRect(0, 0, this.canvas!.width, this.canvas!.height);
  }

  drawStreets(): void {
    this.streets.forEach(street => {
      street.points.forEach((point, index) => {
        // console.log(point);

        this.ctx!.fillStyle = 'black';
        // this.ctx!.fillRect(point.x * this.SCALE_FACTOR, point.y * this.SCALE_FACTOR, this.SCALE_FACTOR, this.SCALE_FACTOR); // Draw a red square

        if (index == 0) {
          this.ctx!.moveTo(point.x * this.SCALE_FACTOR, point.y * this.SCALE_FACTOR);
        } else {
          this.ctx!.lineTo(point.x * this.SCALE_FACTOR, point.y * this.SCALE_FACTOR);
        }
      });
      this.ctx!.stroke();
    });
  }

  drawAgent(agent: Agent) {
    this.ctx!.fillStyle = 'red';
    this.ctx!.fillRect(agent.position.x * this.SCALE_FACTOR, agent.position.y * this.SCALE_FACTOR, this.SCALE_FACTOR, this.SCALE_FACTOR); // Draw a red square
  }

  addAgent(): void {
    console.log('starting agent');
    (async () => {
      const unlistenAgent = await listen<Agent>('move_agent', (event) => {
        console.log('move agent', event.payload.position);

        this.clearCanvas();
        this.drawStreets();
        this.drawAgent(event.payload)
      })
    })();
    invoke('start_agent');
  }
}

export interface Grid {
  width: number;
  height: number;
  streets: Street[];
  agents: Agent[];
}
export interface Point {
  x: number;
  y: number;
}
export interface Street {
  points: Point[];
}
export interface Agent {
  position: Point;
}