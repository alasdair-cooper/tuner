import solid from "@solidjs/vite-plugin";

export default {
  base: "./",
  plugins: [solid()],
  lint: {
    categories: { correctness: "off" },
    rules: {
      "func-style": ["error", "expression"],
      "prefer-arrow-callback": "error",
    },
  },
};
