import { useEffect, useRef, useState } from 'react';
import { DoorOpen, Pause, Play } from 'lucide-react';
import type { SiteCopy } from '../i18n/translations';
import { VaultFallback } from './VaultFallback';

interface VaultHero3DProps {
  copy: SiteCopy['hero'];
}

function detectWebGlSupport(): boolean {
  if (typeof window === 'undefined' || typeof document === 'undefined') {
    return false;
  }
  try {
    const canvas = document.createElement('canvas');
    const context = canvas.getContext('webgl2') ?? canvas.getContext('webgl');
    return context !== null;
  } catch {
    return false;
  }
}

function prefersReducedMotion(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return false;
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

export function VaultHero3D({ copy }: VaultHero3DProps) {
  const stageRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const [webglAvailable] = useState<boolean>(() => detectWebGlSupport());
  const [staticMode, setStaticMode] = useState<boolean>(() => prefersReducedMotion());
  const [doorsOpen, setDoorsOpen] = useState<boolean>(true);
  const [renderFailed, setRenderFailed] = useState<boolean>(false);

  const doorsOpenRef = useRef<boolean>(doorsOpen);
  doorsOpenRef.current = doorsOpen;

  const isStaticView = !webglAvailable || staticMode || renderFailed;

  useEffect(() => {
    if (isStaticView) {
      return;
    }

    const canvas = canvasRef.current;
    const container = stageRef.current;
    if (!canvas || !container) {
      return;
    }

    let cancelled = false;
    let rafId = 0;
    let isVisible = true;
    let pointerX = 0;
    let pointerY = 0;
    let scrollFactor = 0;

    let cleanupScene: (() => void) | null = null;

    const handlePointerMove = (event: PointerEvent): void => {
      const rect = container.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) {
        return;
      }
      pointerX = ((event.clientX - rect.left) / rect.width - 0.5) * 2;
      pointerY = ((event.clientY - rect.top) / rect.height - 0.5) * 2;
    };

    const handlePointerLeave = (): void => {
      pointerX = 0;
      pointerY = 0;
    };

    const handleScroll = (): void => {
      const y = Math.min(window.scrollY, 420);
      scrollFactor = y / 420;
    };

    const handleVisibility = (): void => {
      isVisible = !document.hidden;
    };

    container.addEventListener('pointermove', handlePointerMove, { passive: true });
    container.addEventListener('pointerleave', handlePointerLeave, { passive: true });
    window.addEventListener('scroll', handleScroll, { passive: true });
    document.addEventListener('visibilitychange', handleVisibility);

    const observer = new IntersectionObserver(
      (entries) => {
        const entry = entries[0];
        if (entry) {
          isVisible = entry.isIntersecting && !document.hidden;
        }
      },
      { threshold: 0.05 },
    );
    observer.observe(container);

    void import('three')
      .then((THREE) => {
        if (cancelled) {
          return;
        }

        const width = Math.max(container.clientWidth, 320);
        const height = 360;

        const renderer = new THREE.WebGLRenderer({
          canvas,
          antialias: true,
          alpha: false,
          powerPreference: 'default',
        });
        renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
        renderer.setSize(width, height, false);
        renderer.outputColorSpace = THREE.SRGBColorSpace;
        renderer.toneMapping = THREE.ACESFilmicToneMapping;
        renderer.toneMappingExposure = 1.05;

        const scene = new THREE.Scene();
        scene.background = new THREE.Color('#0a0d12');
        scene.fog = new THREE.Fog('#0a0d12', 7, 16);

        const camera = new THREE.PerspectiveCamera(42, width / height, 0.1, 40);
        camera.position.set(0, 0.1, 6.2);

        const ambient = new THREE.AmbientLight('#b8c7d9', 0.45);
        scene.add(ambient);

        const keyLight = new THREE.DirectionalLight('#f0f4f8', 0.9);
        keyLight.position.set(3.5, 4, 5);
        scene.add(keyLight);

        const polarEmerald = new THREE.PointLight('#10b981', 2.4, 9);
        polarEmerald.position.set(-1.6, 0.9, -0.4);
        scene.add(polarEmerald);

        const polarTeal = new THREE.PointLight('#2dd4bf', 2.2, 9);
        polarTeal.position.set(1.6, -0.5, -0.2);
        scene.add(polarTeal);

        const vaultRig = new THREE.Group();
        scene.add(vaultRig);

        const disposables: Array<{ dispose: () => void }> = [];

        // Outer architectural vault frame
        const frameMat = new THREE.MeshStandardMaterial({
          color: '#11161f',
          metalness: 0.45,
          roughness: 0.55,
        });
        disposables.push(frameMat);

        const topBeamGeo = new THREE.BoxGeometry(6.2, 0.24, 1.4);
        const sideBeamGeo = new THREE.BoxGeometry(0.26, 3.8, 1.4);
        disposables.push(topBeamGeo, sideBeamGeo);

        const topBeam = new THREE.Mesh(topBeamGeo, frameMat);
        topBeam.position.set(0, 1.9, 0);
        const bottomBeam = new THREE.Mesh(topBeamGeo, frameMat);
        bottomBeam.position.set(0, -1.9, 0);
        const leftBeam = new THREE.Mesh(sideBeamGeo, frameMat);
        leftBeam.position.set(-3.0, 0, 0);
        const rightBeam = new THREE.Mesh(sideBeamGeo, frameMat);
        rightBeam.position.set(3.0, 0, 0);
        vaultRig.add(topBeam, bottomBeam, leftBeam, rightBeam);

        // Obsidian parting vault doors
        const doorGeo = new THREE.BoxGeometry(2.7, 3.52, 0.22);
        const doorMat = new THREE.MeshStandardMaterial({
          color: '#151c27',
          metalness: 0.55,
          roughness: 0.4,
        });
        const seamGeo = new THREE.BoxGeometry(0.05, 3.44, 0.24);
        const seamEmeraldMat = new THREE.MeshBasicMaterial({ color: '#10b981' });
        const seamTealMat = new THREE.MeshBasicMaterial({ color: '#2dd4bf' });
        disposables.push(doorGeo, doorMat, seamGeo, seamEmeraldMat, seamTealMat);

        const leftDoor = new THREE.Group();
        const leftSlab = new THREE.Mesh(doorGeo, doorMat);
        const leftSeam = new THREE.Mesh(seamGeo, seamTealMat);
        leftSeam.position.set(1.34, 0, 0.01);
        leftDoor.add(leftSlab, leftSeam);
        leftDoor.position.set(-1.38, 0, 0.45);

        const rightDoor = new THREE.Group();
        const rightSlab = new THREE.Mesh(doorGeo, doorMat);
        const rightSeam = new THREE.Mesh(seamGeo, seamEmeraldMat);
        rightSeam.position.set(-1.34, 0, 0.01);
        rightDoor.add(rightSlab, rightSeam);
        rightDoor.position.set(1.38, 0, 0.45);

        vaultRig.add(leftDoor, rightDoor);

        // Spatial floating Game Wall tiles revealed behind doors
        const wallGroup = new THREE.Group();
        wallGroup.position.set(0, 0, -1.15);
        vaultRig.add(wallGroup);

        const tileGeo = new THREE.BoxGeometry(1.08, 0.72, 0.06);
        const tileEdgesGeo = new THREE.EdgesGeometry(tileGeo);
        const tileMat = new THREE.MeshStandardMaterial({
          color: '#171e2b',
          metalness: 0.3,
          roughness: 0.5,
        });
        const emeraldEdgeMat = new THREE.LineBasicMaterial({ color: '#10b981' });
        const tealEdgeMat = new THREE.LineBasicMaterial({ color: '#2dd4bf' });
        const slateEdgeMat = new THREE.LineBasicMaterial({ color: '#334155' });
        disposables.push(tileGeo, tileEdgesGeo, tileMat, emeraldEdgeMat, tealEdgeMat, slateEdgeMat);

        const tileMeshes: Array<{ group: InstanceType<typeof THREE.Group>; baseY: number; phase: number }> = [];
        const cols = [-1.25, 0, 1.25];
        const rows = [0.5, -0.45];

        rows.forEach((y, rowIdx) => {
          cols.forEach((x, colIdx) => {
            const tileHolder = new THREE.Group();
            const mesh = new THREE.Mesh(tileGeo, tileMat);
            const edgeMaterial =
              (rowIdx + colIdx) % 3 === 0
                ? emeraldEdgeMat
                : (rowIdx + colIdx) % 3 === 1
                  ? tealEdgeMat
                  : slateEdgeMat;
            const edges = new THREE.LineSegments(tileEdgesGeo, edgeMaterial);
            tileHolder.add(mesh, edges);
            tileHolder.position.set(x, y, (colIdx === 1 ? 0.14 : 0) - rowIdx * 0.08);
            wallGroup.add(tileHolder);
            tileMeshes.push({ group: tileHolder, baseY: y, phase: rowIdx * 1.4 + colIdx * 0.9 });
          });
        });

        const handleResize = (): void => {
          const nextWidth = Math.max(container.clientWidth, 320);
          camera.aspect = nextWidth / height;
          camera.updateProjectionMatrix();
          renderer.setSize(nextWidth, height, false);
        };

        window.addEventListener('resize', handleResize);

        let elapsed = 0;
        let lastTime = performance.now();

        const animate = (now: number): void => {
          rafId = window.requestAnimationFrame(animate);
          if (!isVisible) {
            lastTime = now;
            return;
          }

          const delta = Math.min((now - lastTime) / 1000, 0.05);
          lastTime = now;
          elapsed += delta;

          const openTarget = doorsOpenRef.current ? 1 : Math.min(scrollFactor * 1.2, 0.95);
          const targetOffset = 1.38 + openTarget * 1.42;

          leftDoor.position.x = THREE.MathUtils.lerp(leftDoor.position.x, -targetOffset, 0.08);
          rightDoor.position.x = THREE.MathUtils.lerp(rightDoor.position.x, targetOffset, 0.08);

          vaultRig.rotation.y = THREE.MathUtils.lerp(vaultRig.rotation.y, pointerX * 0.14, 0.06);
          vaultRig.rotation.x = THREE.MathUtils.lerp(vaultRig.rotation.x, -pointerY * 0.06, 0.06);

          for (const tile of tileMeshes) {
            tile.group.position.y = tile.baseY + Math.sin(elapsed * 0.9 + tile.phase) * 0.035;
          }

          renderer.render(scene, camera);
        };

        rafId = window.requestAnimationFrame(animate);

        cleanupScene = () => {
          window.cancelAnimationFrame(rafId);
          window.removeEventListener('resize', handleResize);
          for (const item of disposables) {
            item.dispose();
          }
          renderer.dispose();
        };
      })
      .catch(() => {
        if (!cancelled) {
          setRenderFailed(true);
        }
      });

    return () => {
      cancelled = true;
      window.cancelAnimationFrame(rafId);
      observer.disconnect();
      container.removeEventListener('pointermove', handlePointerMove);
      container.removeEventListener('pointerleave', handlePointerLeave);
      window.removeEventListener('scroll', handleScroll);
      document.removeEventListener('visibilitychange', handleVisibility);
      if (cleanupScene) {
        cleanupScene();
      }
    };
  }, [isStaticView]);

  const statusText = !webglAvailable || renderFailed
    ? copy.vaultStatusFallback
    : staticMode
      ? copy.vaultStatusStatic
      : copy.vaultStatusLive;

  return (
    <div className="vault-stage" ref={stageRef}>
      <div className="vault-stage__viewport">
        {isStaticView ? (
          <VaultFallback doorsOpen={doorsOpen} ariaLabel={copy.vaultAriaLabel} />
        ) : (
          <canvas
            ref={canvasRef}
            className="vault-stage__canvas"
            role="img"
            aria-label={copy.vaultAriaLabel}
          />
        )}
      </div>

      <div className="vault-stage__toolbar">
        <span className="vault-stage__status">{statusText}</span>
        <div className="vault-stage__controls">
          <button
            type="button"
            className="btn btn--secondary btn--compact"
            onClick={() => {
              setDoorsOpen((prev) => !prev);
            }}
            aria-pressed={doorsOpen}
          >
            <DoorOpen size={16} strokeWidth={1.5} aria-hidden="true" />
            <span>{doorsOpen ? copy.closeDoors : copy.openDoors}</span>
          </button>

          <button
            type="button"
            className="btn btn--secondary btn--compact btn--toggle"
            onClick={() => {
              setStaticMode((prev) => !prev);
            }}
            aria-pressed={staticMode}
          >
            {staticMode ? (
              <Play size={16} strokeWidth={1.5} aria-hidden="true" />
            ) : (
              <Pause size={16} strokeWidth={1.5} aria-hidden="true" />
            )}
            <span>{staticMode ? copy.toggleResume : copy.togglePause}</span>
          </button>
        </div>
      </div>
    </div>
  );
}
