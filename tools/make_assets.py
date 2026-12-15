#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: doca de carga — grua içando caixa rotulada para o contêiner
FORMATO ABERTO, pilha de caixas ao lado. Dados reais da demo (12
registros em 3 fontes). O GIF anima a caixa subindo.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf",
             "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def caixa(dr, x, y, w, rotulo, detalhe):
    dr.rounded_rectangle([x, y, x + w, y + 52], 5, fill=(217, 189, 138),
                         outline=(138, 106, 53), width=3)
    dr.line([(x, y + 16), (x + w, y + 16)], fill=(138, 106, 53), width=2)
    dr.rectangle([x + 10, y + 22, x + w - 10, y + 44], fill=(255, 253, 244),
                 outline=(138, 106, 53))
    dr.text((x + 16, y + 25), rotulo, font=fonte(14, True), fill=(90, 67, 24))
    dr.text((x + w + 10, y + 26), detalhe, font=fonte(14), fill=(34, 48, 58))


def cena(altura_caixa):
    img = Image.new("RGB", (L, A), (191, 217, 226))
    dr = ImageDraw.Draw(img)
    # céu e chão da doca
    dr.rectangle([0, 348, L, A], fill=(110, 96, 73))
    for x in range(0, L, 64):
        dr.line([(x, 348), (x - 30, A)], fill=(90, 78, 58), width=3)
    dr.line([(0, 348), (L, 348)], fill=(74, 63, 46), width=5)
    # grua
    dr.rectangle([96, 84, 112, 348], fill=(55, 71, 79))
    dr.rectangle([60, 84, 560, 98], fill=(55, 71, 79))
    dr.line([(104, 84), (540, 98)], fill=(55, 71, 79), width=3)
    dr.rectangle([62, 332, 146, 348], fill=(38, 50, 56))
    # cabo + caixa içada (animada)
    cx, topo = 452, 98 + altura_caixa
    dr.line([(cx, 98), (cx, topo)], fill=(38, 50, 56), width=3)
    caixa(dr, cx - 78, topo, 156, "pedidos.csv", "")
    # contêiner canelado
    x0, y0, x1, y1 = 470, 196, 788, 348
    dr.rounded_rectangle([x0, y0, x1, y1], 6, fill=(181, 83, 60),
                         outline=(122, 46, 29), width=5)
    for x in range(x0 + 18, x1 - 60, 34):
        dr.line([(x, y0 + 8), (x, y1 - 8)], fill=(163, 74, 51), width=13)
    dr.rectangle([x1 - 58, y0, x1, y1], fill=(163, 74, 51),
                 outline=(122, 46, 29), width=4)
    dr.text((x0 + 20, y0 + 18), "FORMATO ABERTO", font=fonte(24, True),
            fill=(255, 233, 221))
    dr.text((x0 + 20, y0 + 54), "3 fontes · 12 registros", font=fonte(17),
            fill=(255, 217, 201))
    dr.text((x0 + 20, y0 + 80), "JSON · CSV · Markdown", font=fonte(16),
            fill=(255, 217, 201))
    dr.text((x0 + 20, y0 + 112), "sha256 em cada caixa", font=fonte(14),
            fill=(255, 217, 201))
    # pilha de caixas esperando
    caixa(dr, 40, 292, 190, "contatos.json", "4 registros")
    caixa(dr, 56, 236, 190, "notas.xml", "3 registros")
    # título e rodapé
    dr.text((26, 20), "ARA 651 — Exportador Universal", font=fonte(30, True),
            fill=(23, 58, 77))
    dr.text((26, 58), "dados saindo de qualquer serviço em formato aberto",
            font=fonte(17), fill=(61, 90, 107))
    dr.text((26, 424), "simulação local · 127.0.0.1:6510 · nenhum serviço acessado",
            font=fonte(15), fill=(247, 234, 210))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(46).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(96 - int(72 * (i / 11))) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
