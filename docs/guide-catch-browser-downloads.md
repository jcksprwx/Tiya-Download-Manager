# Tutorial: catch downloads from your browser

[← Back to docs index](README.md)

Set up the extension once, and every download link you click in Firefox, Chrome, Edge, Brave, Opera, Vivaldi or Helium goes to TDM.

## Before you start

On Windows, TDM must be installed with the setup, with **Set up browser integration (Chrome, Edge, Brave, Firefox)** ticked. It is ticked by default. If you're not sure, run the setup again. A portable copy can't do this. On Linux and macOS, start TDM once: it sets browser integration up itself.

TDM's **Add Tiya Download Manager to your browser** window, which opens at each start until a browser's extension has reached TDM, shows **Show me how** for each browser to open this manual installation guide.

Once it is set up, a download link goes like this:

<!-- steps -->

1. ![Download File Info in TDM for a file clicked in the browser](images/help/catch-file-info.webp)
   *Click a download link in the browser: Download File Info opens in TDM.*
2. ![The progress window of a download coming in over several connections](images/help/catch-progress.webp)
   *Start Download: the progress window shows it coming in.*
3. ![Download complete, with Open, Open with..., Open folder and Close](images/help/catch-complete.webp)
   *Download complete: Open the file, or Open folder.*

## In Chrome, Edge, Brave, Opera or Vivaldi (Manual install)

The TDM extension is bundled with your installation and is not yet listed on the Chrome Web Store. Add it by hand:

1. Open your browser's extensions page: type `chrome://extensions`, `edge://extensions` or `brave://extensions` in the address bar.
2. Turn on **Developer mode**.
3. Click **Load unpacked**.
4. Choose the `extension\chromium` folder inside TDM's folder. If you installed TDM for yourself, that is `%LOCALAPPDATA%\Programs\Tiya Download Manager\extension\chromium`; you can paste that path into the folder box.
5. **Tiya Download Manager** appears. Make sure it is turned on.
6. Go to a web page and click a download link, for example a ZIP or an EXE.
7. TDM opens **Download File Info** instead of the browser downloading the file. Click **Start Download**.

## In Firefox (Manual install)

1. Open `about:debugging#/runtime/this-firefox` (or `about:addons` → gear icon → **Install Add-on From File...** if signed).
2. Load `extension\mdm-firefox.xpi` (or `extension\manifest.firefox.json` via **Load Temporary Add-on...**) from TDM's installation folder.
3. Go to a web page and click a download link, for example a ZIP or an EXE: TDM opens **Download File Info**. Click **Start Download**.

You don't need to start TDM first: if it isn't running, it starts by itself.

## Choose what TDM takes

- **Which file types:** **Options → File types → Automatically start downloading the following file types**. Add or remove types, separated by spaces.
- **Sites to leave alone:** **Options → File types → Don't start downloading automatically from the following sites**. Add the site's name, for example `example.com`: it covers `www.example.com` and the site's other subdomains, and the files its pages link to on another server.
- **One browser only:** **Options → General → Capture downloads from the following browsers**. Untick the ones TDM should leave alone.

![Options, File types: the file types TDM takes from the browser, and the sites it leaves alone](images/help/catch-file-types.webp)
*1 the file types TDM takes, 2 the sites it leaves to the browser.*

Everything TDM doesn't take stays with the browser.

## Download a link the browser would open

Links to a PDF or a video file, which the browser would open itself, go to TDM too when their type is listed. To leave one to the browser, hold **Alt** while clicking it: the browser opens it as a plain click would. Any other link: right-click it and choose **Download with Tiya Download Manager**, which takes any type.

## Next steps

- [Browser integration in detail (Firefox, private windows, what is sent) →](browser-integration.md)
- [If the browser doesn't hand downloads over →](troubleshooting.md#the-browser-doesnt-send-downloads-to-mdm)
- [Download overnight →](guide-download-overnight.md)
