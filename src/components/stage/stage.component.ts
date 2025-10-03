import { ChangeDetectionStrategy, Component, CUSTOM_ELEMENTS_SCHEMA, inject, signal } from '@angular/core';
import { injectAutoEffect, PixiComponent, PixiContainer } from '@klerick/ng-pixijs';
import { Application, Container, Graphics, Texture } from 'pixi.js';
import {invoke} from "@tauri-apps/api/core";
import {Grid, Point, Street} from "../canvas/canvas.component";

@PixiContainer(true)
@Component({
    selector: 'app-stage',
    imports: [],
    templateUrl: './stage.component.html',
    standalone: true,
    changeDetection: ChangeDetectionStrategy.OnPush,
    schemas: [CUSTOM_ELEMENTS_SCHEMA],
})
export class StageComponent extends PixiComponent<Container>{
    private readonly application = inject(Application);
    private readonly autoEffect = injectAutoEffect();
    protected texture!: Texture
    protected textureWidth!: number
    protected textureHeight!: number
    protected show = false
    protected rectXPosition = signal(20)
    private direction: 'right' | 'left' = 'right'


    protected readonly rectForTexture = new Graphics()
        .rect(0, 0, 9.5, 9.5).fill({ color: 'white' })
        .stroke({ width: 0.5, color: 0xd9d9d9 });

    onPixiInit(): void {
        this.textureWidth = this.application.screen.width;
        this.textureHeight = this.application.screen.height;
        this.autoEffect(() => {
            this.texture = this.application.renderer.generateTexture(this.rectForTexture)
        })
        this.show = true

        invoke<Grid>("get_grid").then(grid => {
            console.log('stage get grid', grid)
            this.streets = grid.streets;
            this.streetTexture.set(this.application.renderer.generateTexture(
                this.generateStreetsTexture(this.streets)
            ));
        })

    }

    private streets: Street[] = [];

    streetTextureSignal = signal<Graphics | null>(null);
    // protected streetTexture = this.streetTextureSignal();
    protected streetTexture = signal<Texture | undefined>(undefined);

    // generateStreetTexture(street: Street) {
    //     let streetTexture = new Graphics();
    //     street.points.forEach((point, index) => {
    //         if (index == 0) {
    //             streetTexture.moveTo(point.x, point.y);
    //         } else {
    //             streetTexture.lineTo(point.x, point.y);
    //         }
    //         streetTexture.stroke({ width: 2, color: '#000000' });
    //     })
    //     return streetTexture;
    // }

    generateStreetsTexture(streets: Street[]) {
        let streetTexture = new Graphics();
        streets.forEach(street => {
            street.points.forEach((point, index) => {
                if (index == 0) {
                    streetTexture.moveTo(point.x, point.y);
                } else {
                    streetTexture.lineTo(point.x, point.y);
                }
            })
        })
        streetTexture.stroke({ width: 2, color: '#000000' });
        return streetTexture;
    }

    onRender(){
        // this.streetTextureSignal.set(this.generateStreetTexture(this.streets[0]));
        // let rectXPosition = this.rectXPosition()
        // if (this.direction === 'right') {
        //     rectXPosition += 0.5;
        //
        //     if (rectXPosition > 100) {
        //         this.direction = 'left'
        //     }
        // }
        //
        // if (this.direction === 'left') {
        //     rectXPosition -= 0.5;
        //
        //     if (rectXPosition < 20) {
        //         this.direction = 'right'
        //     }
        // }
        //
        // this.rectXPosition.set(
        //     rectXPosition
        // )
    }
}
