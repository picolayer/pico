// Safari runs this on the page before pico's share sheet opens: the page's title, its address,
// and the text you selected on it.
var Page = function () {};

Page.prototype = {
  run: function (args) {
    var selection = "";
    try {
      selection = window.getSelection().toString();
    } catch (e) {}
    args.completionFunction({ title: document.title, url: document.URL, selection: selection });
  },
  finalize: function (args) {},
};

var ExtensionPreprocessingJS = new Page();
