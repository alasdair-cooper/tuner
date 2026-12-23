import init, { WebCore } from "../generated/tuner_core.js";

type Request = { effect: { Render: unknown } };
type ViewModel = { greeting: string };

export const loadGreeting = async (): Promise<string> => {
  await init();
  const core = new WebCore();
  try {
    const requests: Request[] = JSON.parse(core.update(JSON.stringify("Initialize")));
    if (!requests.some(({ effect }) => Object.hasOwn(effect, "Render"))) {
      throw new Error("The core did not request a render");
    }
    const view: ViewModel = JSON.parse(core.view());
    return view.greeting;
  } finally {
    core.free();
  }
};
