import { createSignal, For, onCleanup } from "solid-js";
import { render } from "@solidjs/web";
import { loadCore, instruments, type Instrument, type Pitch, type StringView, type TunerCore } from "./core";
import { TunerAudio } from "./audio";
import "./tuner.css";

const root = document.getElementById("app")!;

const Icon = (props: { name: "mic" | "speaker" | "unheard" }) => (
  <svg viewBox="0 0 24 24" class="icon" aria-hidden="true">
    {props.name === "mic" && <><rect x="9" y="3" width="6" height="12" rx="3" /><path d="M6 11v1a6 6 0 0 0 12 0v-1m-6 7v3m-3 0h6" /></>}
    {props.name === "speaker" && <path d="M3 9h4l5-4v14l-5-4H3zm13 0a4 4 0 0 1 0 6m2.5-8.5a7.5 7.5 0 0 1 0 11" />}
    {props.name === "unheard" && <><circle cx="12" cy="12" r="8" stroke-dasharray="3 3" /><path d="M9 12h6" /></>}
  </svg>
);

const describeCents = (value: number, nearCenter: string) => {
  const cents = Math.round(Math.abs(value));
  if (cents === 0) return nearCenter;
  return `${cents} ${cents === 1 ? "cent" : "cents"} ${value < 0 ? "flat" : "sharp"}`;
};

const pitchDescription = ({ pitch }: StringView) => {
  if (pitch?.Ghost) return `not heard, last pitch ${describeCents(pitch.Ghost.cents, "near center")}`;
  if (!pitch?.Live) return "not heard";
  if (pitch.Live.in_tune) return "in tune";
  return describeCents(pitch.Live.cents, "near center, not yet steady");
};

const PitchDot = (props: { pitch: Pitch | null }) => {
  const marker = () => props.pitch?.Live ?? props.pitch?.Ghost;
  return <>{marker() && (
    <i
      class={`dot${props.pitch?.Ghost ? " ghost" : props.pitch?.Live?.in_tune ? " tuned" : ""}`}
      style={{
        top: `clamp(14px, ${(marker()?.position ?? 0.5) * 100}%, calc(100% - 14px))`,
        opacity: props.pitch?.Ghost?.opacity ?? 1,
      }}
    />
  )}</>;
};

const App = (props: { core: TunerCore }) => {
  const core = props.core;
  const audio = new TunerAudio();
  const [view, setView] = createSignal(core.view());
  const [error, setError] = createSignal("");
  const [starting, setStarting] = createSignal(false);
  let operation = 0;
  let watchdog: ReturnType<typeof setTimeout> | undefined;
  const listening = () => view().mode === "Listening";
  const playing = () => view().mode === "Tone";

  const stop = () => {
    operation++;
    clearTimeout(watchdog);
    audio.stop();
    setStarting(false);
    setView(core.update("Stop"));
  };

  const fail = (message: string) => {
    stop();
    setError(message);
  };

  const toggleMic = async () => {
    setError("");
    if (listening() || starting()) {
      stop();
      return;
    }
    stop();
    const token = operation;
    setStarting(true);
    const lost = () => fail("Microphone disconnected. Try listening again.");
    const renewWatchdog = () => {
      clearTimeout(watchdog);
      watchdog = setTimeout(lost, 700);
    };
    try {
      await audio.listen(() => {
        setView(core.update("Listen"));
        setStarting(false);
        renewWatchdog();
      }, (rate, samples) => {
        renewWatchdog();
        const next = core.audio(rate, samples);
        if (next) setView(next);
      }, lost);
    } catch (cause) {
      if (operation !== token) return;
      fail(cause instanceof DOMException && cause.name === "NotAllowedError"
        ? "Allow microphone access in your browser, then try again."
        : !navigator.mediaDevices?.getUserMedia
          ? "Microphone access requires HTTPS or localhost."
          : "Could not start the microphone. Try again.");
    }
  };

  const selectInstrument = (instrument: Instrument) => {
    setError("");
    if (playing()) stop();
    setView(core.update({ SelectInstrument: instrument }));
  };

  const toggleTone = async (index: number) => {
    const string = view().strings[index];
    setError("");
    stop();
    if (string.playing) return;
    const token = operation;
    setView(core.update({ PlayTone: index }));
    try {
      await audio.play(string.hz);
    } catch {
      if (operation === token) fail("Could not play the reference tone.");
    }
  };

  const onVisibility = () => {
    if (document.hidden) stop();
  };
  window.addEventListener("pagehide", stop);
  document.addEventListener("visibilitychange", onVisibility);
  onCleanup(() => {
    stop();
    window.removeEventListener("pagehide", stop);
    document.removeEventListener("visibilitychange", onVisibility);
    core.dispose();
  });

  return (
    <main class="tuner" aria-label="Tuner">
      <header class="toolbar">
        <label class="instrument">
          <span class="sr-only">Instrument</span>
          <select value={view().instrument} onChange={(e) => selectInstrument(e.currentTarget.value as Instrument)}>
            <For each={instruments}>{(instrument) => <option>{instrument}</option>}</For>
          </select>
        </label>
        <div class="audio-controls">
          <span class="reference">A4 = {view().reference_hz} Hz</span>
          <button
            class={`audio-button${playing() ? " tone" : listening() || starting() ? " active" : ""}`}
            aria-label={starting() ? "Cancel microphone request" : playing() ? "Stop reference tone" : listening() ? "Stop listening" : "Start listening"}
            title={starting() ? "Waiting for microphone" : playing() ? "Stop reference tone" : listening() ? "Listening — stop" : "Start listening"}
            onClick={() => playing() ? stop() : void toggleMic()}
          >
            <Icon name={playing() ? "speaker" : "mic"} />
          </button>
        </div>
      </header>
      {error() && <p class="error" role="alert">{error()}</p>}
      <div class="board">
        <div class="plot" aria-hidden="true">
          <For each={view().strings} keyed={false}>{(string) =>
            <div class={`lane${listening() && !string().pitch?.Live ? " unheard" : ""}${string().playing ? " sounding" : ""}`}>
              <div class="wire" />
              <PitchDot pitch={string().pitch} />
            </div>
          }</For>
        </div>
        <div class="notes">
          <For each={view().strings} keyed={false}>{(string, index) =>
            <button
              class={`note${string().playing ? " sounding" : ""}`}
              aria-pressed={string().playing ? "true" : "false"}
              aria-label={string().playing ? `Stop ${string().note} tone` : `${string().note}${listening() ? `, ${pitchDescription(string())}` : ""}; play reference tone`}
              title={`Play ${string().note} reference tone`}
              onClick={() => void toggleTone(index)}
            >
              {string().note}
              {listening() && !string().pitch?.Live && <Icon name="unheard" />}
            </button>
          }</For>
        </div>
      </div>
      <footer><a href="./privacy.html">Privacy policy</a></footer>
    </main>
  );
};

loadCore().then((core) => {
  render(() => <App core={core} />, root);
}).catch(error => {
  console.error(error);
  render(() => <main><p role="status">Could not load Tuner. Reload to try again.</p></main>, root);
});
