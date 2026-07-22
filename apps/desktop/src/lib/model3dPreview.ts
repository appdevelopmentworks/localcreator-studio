import * as THREE from "three";
import type { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";

export function frameModel3dPreview(
  camera: THREE.PerspectiveCamera,
  controls: OrbitControls,
  directional: THREE.DirectionalLight,
  grid: THREE.GridHelper,
  modelPivot: THREE.Group,
): boolean {
  modelPivot.updateMatrixWorld(true);
  const originalBounds = new THREE.Box3().setFromObject(modelPivot);
  if (originalBounds.isEmpty()) {
    return false;
  }

  const center = originalBounds.getCenter(new THREE.Vector3());
  modelPivot.position.sub(center);
  modelPivot.updateMatrixWorld(true);

  const bounds = new THREE.Box3().setFromObject(modelPivot);
  const size = bounds.getSize(new THREE.Vector3());
  const maxDimension = Math.max(size.x, size.y, size.z, 0.01);
  const boundingSphere = bounds.getBoundingSphere(new THREE.Sphere());
  const verticalFov = THREE.MathUtils.degToRad(camera.fov);
  const horizontalFov =
    2 * Math.atan(Math.tan(verticalFov / 2) * camera.aspect);
  const distance =
    Math.max(
      boundingSphere.radius / Math.sin(verticalFov / 2),
      boundingSphere.radius / Math.sin(horizontalFov / 2),
    ) * 1.18;
  const cameraDirection = new THREE.Vector3(1, 0.65, 1).normalize();

  camera.position.copy(cameraDirection.multiplyScalar(distance));
  camera.near = Math.max(distance / 100, 0.001);
  camera.far = Math.max(distance * 100, 10);
  camera.updateProjectionMatrix();
  controls.target.set(0, 0, 0);
  controls.minDistance = Math.max(distance * 0.25, 0.02);
  controls.maxDistance = Math.max(distance * 8, 10);
  controls.update();

  directional.position.set(distance, distance * 1.4, distance);
  const gridScale = Math.max(maxDimension * 2.5, 1) / 3;
  grid.scale.setScalar(gridScale);
  grid.position.y = -size.y / 2 - maxDimension * 0.025;
  return true;
}
