import { Composition } from 'remotion';
import { INTRO_FRAMES, Intro } from './Intro';
import { FPS } from './style';

export const Root = () => (
  <>
    <Composition
      id="Intro"
      component={Intro}
      durationInFrames={INTRO_FRAMES}
      fps={FPS}
      width={1920}
      height={1080}
    />
  </>
);
