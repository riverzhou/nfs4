#!/usr/bin/env python3
"""Save the retail driver's final 4K image from a RenderDoc capture.

Run this with RenderDoc's embedded Python (qrenderdoc --ui-python), because it
needs the `renderdoc` replay module:

    set RDC_CAPTURE=D:\GitHub\nfs4\build\rdc\ready1.rdc
    set RDC_OUT=D:\GitHub\nfs4\build\recon\retail_4k.png
    build\tools\RenderDoc_1.47_64\qrenderdoc.exe --ui-python ^
        tools\frame_recon\rdc_save_4k.py %RDC_CAPTURE%

`ready1`'s final present is event 1278 and the presented swapchain image is
ResourceId 4447.  The replay is moved to that event, then the texture is saved
with TextureSave at 3840x2160.  This is a reference render of the retail frame,
not a RenderDoc-independent reconstruction.
"""

import os
import sys
import traceback

import renderdoc as rd

CAPTURE = os.environ.get("RDC_CAPTURE", r"D:\GitHub\nfs4\build\rdc\ready1.rdc")
OUT = os.environ.get("RDC_OUT", r"D:\GitHub\nfs4\build\recon\retail_4k.png")
EVENT = int(os.environ.get("RDC_EVENT", "1278"))
RESOURCE = os.environ.get("RDC_RESOURCE", "ResourceId::4447")
LOG = os.environ.get("RDC_LOG", r"D:\GitHub\nfs4\build\tools\rdc_save_4k.log")

log = open(LOG, "w", encoding="utf-8")


def p(*args):
    print(*args, file=log, flush=True)


try:
    cap = rd.OpenCaptureFile()
    result = cap.OpenFile(CAPTURE, "", None)
    p("open", result)
    if result != rd.ResultCode.Succeeded:
        raise RuntimeError(f"OpenFile: {result}")
    result, controller = cap.OpenCapture(rd.ReplayOptions(), None)
    p("capture", result)
    if result != rd.ResultCode.Succeeded:
        raise RuntimeError(f"OpenCapture: {result}")

    controller.SetFrameEvent(EVENT, True)
    texture = None
    for t in controller.GetTextures():
        if str(t.resourceId) == RESOURCE:
            texture = t
            break
    if texture is None:
        raise RuntimeError(f"texture {RESOURCE} not found")
    p("texture", texture.resourceId, texture.width, texture.height, texture.format.Name())

    save = rd.TextureSave()
    save.resourceId = texture.resourceId
    save.destType = rd.FileType.PNG
    saved = controller.SaveTexture(save, OUT)
    p("save", saved, OUT)

    controller.Shutdown()
    cap.Shutdown()
except Exception:
    traceback.print_exc(file=log)
    log.close()
    sys.exit(1)

log.close()
sys.exit(0)
