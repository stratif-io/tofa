import { Composition, Still } from "remotion";
import { ScanCamTour, TOTAL_FRAMES } from "./compositions/Tour";
import { MacAppDemo, MAC_APP_TOTAL_FRAMES } from "./compositions/MacApp";
import { Film } from "./film/Film";
import { GuidePictures, PICTURE } from "./film/GuidePictures";
import { GUIDES } from "./film/pictures";
import { LENGTH } from "./film/script";
import { ThreeFaces } from "./film/ThreeFaces";
import { at, FPS, HEIGHT, WIDTH } from "./film/timeline";
// Side-effect import: registers Google Fonts with Remotion before any frame
// is rendered, so JetBrains Mono / Inter / Fraunces are guaranteed available.
import "./theme/tokens";

export const RemotionRoot: React.FC = () => {
  return (
    <>
      <Composition
        id="Film"
        component={Film}
        durationInFrames={at(LENGTH)}
        fps={FPS}
        width={WIDTH}
        height={HEIGHT}
      />
      <Still id="ThreeFaces" component={ThreeFaces} width={WIDTH} height={HEIGHT} />
      <Composition id="GuidePictures" component={GuidePictures} durationInFrames={GUIDES.length} fps={FPS} {...PICTURE} />
      <Composition
        id="ScanCamTour"
        component={ScanCamTour}
        durationInFrames={TOTAL_FRAMES}
        fps={30}
        width={1280}
        height={800}
      />
      <Composition
        id="MacAppDemo"
        component={MacAppDemo}
        durationInFrames={MAC_APP_TOTAL_FRAMES}
        fps={30}
        width={1280}
        height={800}
      />
    </>
  );
};
