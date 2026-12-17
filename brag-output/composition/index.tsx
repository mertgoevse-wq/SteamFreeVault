import { Composition, registerRoot } from "remotion";
import { Composition as BragVideo } from "./Root";
import "./style.css";

export const RemotionRoot = () => {
  return (
    <Composition
      id="BragVideo"
      component={BragVideo}
      durationInFrames={600}
      fps={30}
      width={1920}
      height={1080}
    />
  );
};

registerRoot(RemotionRoot);
