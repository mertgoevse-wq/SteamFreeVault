import { Composition, registerRoot } from "remotion";
import { Composition as BragVideo, TeaserComposition, VerticalComposition } from "./Root";
import "./style.css";

export const RemotionRoot = () => {
  return (
    <>
      <Composition
        id="BragVideo"
        component={BragVideo}
        durationInFrames={1350}
        fps={30}
        width={1920}
        height={1080}
      />
      <Composition
        id="AuroraTeaser"
        component={TeaserComposition}
        durationInFrames={450}
        fps={30}
        width={1920}
        height={1080}
      />
      <Composition
        id="AuroraVertical"
        component={VerticalComposition}
        durationInFrames={450}
        fps={30}
        width={1080}
        height={1920}
      />
    </>
  );
};

registerRoot(RemotionRoot);
