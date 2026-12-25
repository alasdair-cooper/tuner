import init, { WebCore } from "../generated/tuner_core.js";

export const instruments = ["Violin", "Viola", "Cello", "Bass"] as const;
export type Instrument = typeof instruments[number];
type Event = "Listen" | "Stop" | { SelectInstrument: Instrument } | { PlayTone: number };
export type Pitch =
  | { Live: { cents: number; position: number; in_tune: boolean }; Ghost?: never }
  | { Ghost: { cents: number; position: number; opacity: number }; Live?: never };
export type StringView = { note: string; hz: number; pitch: Pitch | null; playing: boolean };
type ViewModel = {
  instrument: Instrument;
  mode: "Idle" | "Listening" | "Tone";
  reference_hz: number;
  strings: StringView[];
};

export const loadCore = async () => {
  await init();
  const core = new WebCore();
  return {
    view: (): ViewModel => JSON.parse(core.view()),
    update: (event: Event): ViewModel => JSON.parse(core.update(JSON.stringify(event))),
    audio: (rate: number, samples: Float32Array): ViewModel | undefined => {
      const view = core.audio(rate, samples);
      return view === undefined ? undefined : JSON.parse(view);
    },
    dispose: () => core.free(),
  };
};

export type TunerCore = Awaited<ReturnType<typeof loadCore>>;
