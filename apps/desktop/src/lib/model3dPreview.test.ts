import * as THREE from "three";
import type { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { describe, expect, it, vi } from "vitest";

import { frameModel3dPreview } from "./model3dPreview";

function createControls(): OrbitControls {
  return {
    target: new THREE.Vector3(),
    minDistance: 0,
    maxDistance: Infinity,
    update: vi.fn(),
  } as unknown as OrbitControls;
}

describe("frameModel3dPreview", () => {
  it("centers an offset model and frames the camera around it", () => {
    const camera = new THREE.PerspectiveCamera(45, 1, 0.01, 100);
    const controls = createControls();
    const directional = new THREE.DirectionalLight();
    const grid = new THREE.GridHelper(3, 12);
    const modelPivot = new THREE.Group();
    const model = new THREE.Mesh(new THREE.BoxGeometry(4, 2, 3));
    model.position.set(50, -10, 20);
    modelPivot.add(model);

    expect(
      frameModel3dPreview(camera, controls, directional, grid, modelPivot),
    ).toBe(true);

    const bounds = new THREE.Box3().setFromObject(modelPivot);
    expect(bounds.getCenter(new THREE.Vector3()).length()).toBeLessThan(0.0001);
    expect(controls.target.length()).toBe(0);
    expect(camera.position.length()).toBeGreaterThan(7);
    expect(camera.far).toBeGreaterThan(camera.near);
    expect(controls.update).toHaveBeenCalled();
  });

  it("rejects a GLB scene without visible bounds", () => {
    const camera = new THREE.PerspectiveCamera(45, 1, 0.01, 100);
    const controls = createControls();

    expect(
      frameModel3dPreview(
        camera,
        controls,
        new THREE.DirectionalLight(),
        new THREE.GridHelper(3, 12),
        new THREE.Group(),
      ),
    ).toBe(false);
  });
});
