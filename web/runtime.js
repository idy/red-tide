addToLibrary({
  red_tide_active: () => window.gizletInput.active() ? 1 : 0,
  red_tide_chinese: () => navigator.language.split("-")[0].toLowerCase() === "zh" ? 1 : 0,
  red_tide_viewport_width: () => window.gizletViewport.pixelWidth,
  red_tide_viewport_height: () => window.gizletViewport.pixelHeight,

  red_tide_load__deps: ["$lengthBytesUTF8", "$stringToUTF8"],
  red_tide_load(destination, size) {
    if (!destination || size < 1) return 0;
    const data = window.gizletInput.storage.getItem("red-tide") || "";
    return stringToUTF8(lengthBytesUTF8(data) < size ? data : "", destination, size);
  },

  red_tide_save__deps: ["$UTF8ToString"],
  red_tide_save(source) {
    if (source) window.gizletInput.storage.setItem("red-tide", UTF8ToString(source));
  },
});
