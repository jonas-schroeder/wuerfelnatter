#!/usr/bin/python3

import sys
import socket
from PIL import Image

sock = socket.create_connection((sys.argv[1], int(sys.argv[2])))

offset = (350, 2500)


def pixel(x, y, r, g, b, a=255):
    if a == 255:
        sock.send(b"PX %d %d %02x%02x%02x\n" % (x, y, r, g, b))
    else:
        sock.send(b"PX %d %d %02x%02x%02x%02x\n" % (x, y, r, g, b, a))


im = Image.open(sys.argv[3]).convert("RGBA")
_, _, w, h = im.getbbox()
for x in range(w):
    for y in range(h):
        r, g, b, a = im.getpixel((x, y))
        pixel(x + offset[0], y + offset[1], r, g, b, a)
