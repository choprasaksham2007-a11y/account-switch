"""Render a custom vector mark from scratch for the extension and store."""
from PIL import Image, ImageDraw
from pathlib import Path
root = Path(__file__).resolve().parents[1]
def draw(size):
    unit=8
    img=Image.new("RGBA",(128*unit,128*unit))
    d=ImageDraw.Draw(img)
    d.rounded_rectangle((0,0,img.width-1,img.height-1),radius=30*unit,fill="#2457ed")
    def arrow(points,color):
        d.polygon([(int(x*unit),int(y*unit)) for x,y in points],fill=color)
    shape=[(23,56),(34,38),(76,38),(76,21),(105,47),(76,73),(76,56)]
    arrow(shape,"white")
    arrow([(128-x,128-y) for x,y in shape],"#bce9ff")
    return img.resize((size,size),Image.Resampling.LANCZOS)
for size in [16,32,48,128]:
    draw(size).save(root/f"extension/icons/{size}.png")
draw(256).save(root/"connector/icon.ico",sizes=[(n,n) for n in (16,24,32,48,64,128,256)])
