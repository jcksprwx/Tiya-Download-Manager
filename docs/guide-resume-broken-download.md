# Tutorial: resume a broken download

[← Back to docs index](README.md)

A download that stopped halfway doesn't have to start over. TDM keeps what it has and continues from there.

## After a cut connection

When the connection drops, TDM retries on its own. In the progress window, the connection table shows **Retrying** and the reason. Usually the download goes on by itself once the connection is back.

If it gives up and shows **Error**:

1. Select the download in the list.
2. Click **Resume** on the toolbar (or right-click → **Resume Download**).

## After a crash or a restart

TDM saves each download's progress as it goes, so a Windows crash, a power cut or closing TDM loses at most the last moments.

1. Start TDM. The download is in the list under **Unfinished**.
2. Select it and click **Resume**.

## When the link has expired

Many sites hand out links that only work for a while, or only while you are signed in. Resuming then fails, because the old address no longer answers.

1. Right-click the download and choose **Refresh download address**.
2. TDM opens the web page the link came from (when it knows it), and the download's **File Properties**. For a download the browser handed over, that's the page you started it from; for an older one, the address the browser sent with it (often only the site's home page).
3. On the web page, start the download again. When the browser hands it to TDM, TDM sees it's the same file (from the same site, with the same name, and the same size when both are known) and gives its address to the waiting download, which continues from where it stopped. There's nothing more to do.
4. Or copy the new download link (right-click → **Copy link**), paste it into **Address** in **File Properties**, click **OK**, then click **Resume**.

A Rapidgator download that stopped because its link expired or was refused waits for a new address the same way, without **Refresh download address**: starting the download again in the browser is enough. For other sites, choose **Refresh download address** first. Only a download the browser hands over by itself gives its address to a waiting one: not **Download with TDM** from the right-click menu, the command line or a script, and never a private window's download, or a private window's waiting one. For Rapidgator, TDM asks the file's page you started the download from for a fresh link by itself, with your browser's sign-in, and goes on without stopping. LuluStream's links expire too: a download added with the video's own link (its watch page or player) gets a fresh one from that link by itself, and one taken from the site's **Download** button gets it from the video's page you started it from.

A video download works the same way. **Refresh download address** first reads the page you picked the video on by itself: when the page names the video's stream under a new key, the download takes it and goes on, with nothing more to do. When it doesn't, the window says so; then open the page (**Open page**) and pick the same video there again (the browser's video button, in the same quality; a private window's pick and a normal window's download never mix, either way), and instead of a new download, the waiting one takes the video's new address and goes on from what it has. A copied link is taken when it is the video's page, or its stream's address with a new key. A video has no file size to check beforehand: the look-up finds the same video there, or the download says why not.

The new address has to point at the same file. TDM checks its size, and the ETag, Last-Modified or digest the site gives when it knows them too, before writing anything; a web page answering in place of the file is refused. A link that doesn't match says why, and the window keeps waiting for the next one. If the file itself changed on the server, TDM stops with **the file changed on the server**.

Some sites give nothing but the size. TDM then compares what you already have with the file at the new address before it goes on, and stops with **the file changed on the server** when anything differs. Up to 8 MB on your disk is compared whole; of more, 4 MB in 32 places spread over it. That much is downloaded again, once for each new address. If the site's links keep ending before that is done, TDM stops after a few of them and says that the link has expired. Another file, or another version that differs in many places, is found this way. One that differs in only a few bytes can still pass when you have more than 8 MB, or when the difference is in the part you don't have yet: if the site publishes a checksum, check the finished file against it (right-click → **Verify checksum...**).

![File Properties with the download's address](images/help/resume-properties.webp)
*Paste the new link into Address, then resume.*

## When the file changed on the server

If the site replaced the file with a new version, the parts TDM has don't fit any more. Right-click the download and choose **Redownload** to start again from the beginning. A finished file is only replaced when the new download completes.

## When resuming isn't possible

Look at **Resume capability** in the progress window. **No** means the server can't send a file in parts. TDM then uses one connection, and a download that stops has to start over. For such servers, avoid stopping the download, and avoid a very low speed limit, which can make the server drop the connection.

When such a server also sends no size (an internet radio, a camera feed), the progress window's button reads **Stop and keep**: it is the only way to keep what arrived, as the finished file. **Stop**, **Stop All**, a queue's stop and **Cancel** keep nothing of it. See [Downloads that never end](connections-and-speed.md#downloads-that-never-end).

## Next steps

- [Connections and resuming in detail →](connections-and-speed.md#resuming)
- [Troubleshooting →](troubleshooting.md)
- [Back to the docs index →](README.md)
