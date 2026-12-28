import { createElement } from "react";
import { defineApplet } from "@rightplace/applet-sdk/v2";
import App from "./App.js";
import "./avatar-maker.css";

export const { mount } = defineApplet({
  id: "@rightplace/avatar-maker",
  bundleId: "rightplace.avatar-maker",
  methods: [],
  entities: [],
  events: [],
  resourceTypes: ["rightplace.avatar-maker.studio"],
  render: ({ ctx, tabPath }) => (tabPath === "settings" || tabPath === "agent" || tabPath === "automate" ? null : createElement(App, { ctx })),
});
