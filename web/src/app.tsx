import { render } from "@solidjs/web";
import { loadGreeting } from "./core";

const root = document.getElementById("app")!;

const App = (props: { greeting: string }) => (
  <main>
    <h1>{props.greeting}</h1>
    <footer><a href="./privacy.html">Privacy policy</a></footer>
  </main>
);

loadGreeting().then(greeting => {
  render(() => <App greeting={greeting} />, root);
}).catch(error => {
  console.error(error);
  render(() => <main><p role="status">Could not load Tuner. Reload to try again.</p></main>, root);
});
