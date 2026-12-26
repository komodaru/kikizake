"""Composite brush observations, separate from gdipbrush's printed getters."""

from hashlib import sha256
import re
import struct


SOURCE = "e0d01dbcdde75f4406f769c9079404e8e15c6b4aaf7d2d201d956cad88763b2c"
_C = "473ecaa5075e8a0ad41c2f9a2ffaf9ab8877a7e9ed5f546987443f836b5321a5"

# Output line, extent, recorded tolerance, call to fill(), brush construction
# and changes visible in the composite. No setter's HRESULT is inferred.
_HATCH = (135, "CreateHatchBrush")
_ORIGIN = (104, "SetRenderingOrigin")
_LINE = (215, "CreateLineBrush")
_TILE = (262, "BitmapSetPixel")
_TEXTURE = (263, "CreateTexture")
SHOTS = {
    **{f"hatch{i}": (3 + 2*i, 8, 8, 0, 132, (126, "CreateHatchBrush")) for i in range(53)},
    "origin_3_6": (110, 8, 8, 0, 136, _HATCH, _ORIGIN),
    "origin_m7_m4": (112, 8, 8, 0, 137, _HATCH, _ORIGIN),
    **{f"grad_wrap{i}": (329 + 3*i, 40, 1, 2, 209, (204, "CreateLineBrush")) for i in range(4)},
    "grad_diag": (341, 16, 16, 2, 216, _LINE),
    "grad_blend": (343, 16, 16, 2, 219, _LINE, (218, "SetLineBlend")),
    "grad_preset": (345, 16, 16, 2, 223, _LINE, (222, "SetLinePresetBlend")),
    "grad_alpha": (347, 16, 1, 2, 226, (225, "CreateLineBrush")),
    "texture": (370, 7, 5, 0, 264, _TILE, _TEXTURE),
    "texture_rot180": (372, 7, 5, 0, 266, _TILE, _TEXTURE, (265, "RotateTextureTransform")),
    "texture_x2": (374, 7, 5, 0, 270, _TILE, (268, "CreateTexture"), (269, "ScaleTextureTransform")),
    "texture_flipxy": (376, 7, 5, 0, 273, _TILE, (272, "CreateTexture")),
}


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed gdipbrush source")
    if [ln for ln, _ in output] != list(range(1, 392)):
        raise ValueError("incomplete or reordered gdipbrush transcript")
    lines = source.splitlines()
    if [ln for ln, text in output if text.startswith("image ")] != [shot[0] for shot in SHOTS.values()]:
        raise ValueError("unexpected gdipbrush image sequence")
    rows = []
    for label, (ln, width, height, tol, fill, *sites) in SHOTS.items():
        result = output[ln - 1][1]
        if output[ln - 2][1] != f"{label} fill 0" or result != f"image {label} {width} {height} {tol}":
            raise ValueError(f"missing successful gdipbrush fill for {label}")
        name = "name" if fill in (132, 209) else f'"{label}"'
        if not lines[fill - 1].strip().startswith(f"fill({name}, b, {width}, {height},"):
            raise ValueError(f"wrong gdipbrush fill site for {label}")
        # The helper always fills and reads back the same bitmap. Distinguish
        # these PNG observations from the standalone status and ARGB samples.
        for line, suffix in (*sites, (105, "FillRectangleI"), (109, "BitmapGetPixel")):
            api = "Gdip" + suffix
            if not re.search(r"\b" + api + r"\(", lines[line - 1]):
                raise ValueError(f"missing {api} at {line}")
            rows.append((api, line, ln, result))
    return rows


def image_path(root, result):
    parts = result.split()
    if len(parts) != 5 or parts[1] not in SHOTS:
        raise ValueError("unreviewed gdipbrush image")
    label = parts[1]
    _, width, height, tol, *_ = SHOTS[label]
    if result != f"image {label} {width} {height} {tol}":
        raise ValueError("unexpected gdipbrush image descriptor")
    relative = f"golden/probes/gdipbrush-32/{label}.png"
    path = root / relative
    if not path.is_file():
        raise ValueError(f"missing gdipbrush recording for {label}")
    data = path.read_bytes()
    header = bytes.fromhex("89504e470d0a1a0a 0000000d 49484452") + struct.pack(">II", width, height)
    if not data.startswith(header) or sha256(data).hexdigest() != IMAGE_SHA256[label]:
        raise ValueError(f"unreviewed gdipbrush image for {label}")
    return relative


IMAGE_SHA256 = {
    "grad_alpha": "5565f1ff04dc3e9c38fa0a5f09dbe5fe91d468167e412e1f3650aa1872efb32b",
    "grad_blend": "85dacb09aa54905c2d3ac39a67c4e642cbce3ae5c48950fd76774f6d7905a34d",
    "grad_diag": "df3ebb49c9fa412ca80c7d1f98406615cddaf6d9133ae9683d397f343184d5b4",
    "grad_preset": "9243940db8b46a53afe19e1b445dcb19678fc8d1fb665f055360d9ff255f823a",
    "grad_wrap0": "c108a372d68c511c38e8a34ac88862e6b57e55ee89bd89bbe82b15988ee27f8f",
    "grad_wrap1": "2dedcfe0bf20dd0a208268cb25f53f41b8a663bac6a61b791a0beb7afb8d526d",
    "grad_wrap2": "c108a372d68c511c38e8a34ac88862e6b57e55ee89bd89bbe82b15988ee27f8f",
    "grad_wrap3": "2dedcfe0bf20dd0a208268cb25f53f41b8a663bac6a61b791a0beb7afb8d526d",
    "hatch0": "255b23a0dcb8d8a30f0b87bb3f806dbb62423a54e5f918ff42d223c8428c00cb",
    "hatch1": "caa6d4e95a9cdbb45716a93644745d8547cb2e7c6ea883c3072d41e9cdbcbc9c",
    "hatch10": "c60dd52658dd74a8d003bba7e134e1f8554282e508626ef7fb29d133af009878",
    "hatch11": "ee91691de844502d1b78fcef12aa1417c8e253184ddcbc6595e9d242a634d045",
    "hatch12": "4971b3fea784f1888fabf797f06868745912e1f38773676a9d7f801fb673a23b",
    "hatch13": "daad8ef69ef928ee8bdb802715694a3074fa79dc59cc7137ae4e18e4b29d2155",
    "hatch14": "6153ec7e9b58aa418dacc96032d53e08960dbd7a81b7f5663bbba78864c498c2",
    "hatch15": "e83edec724245d77db2323de05c548bacda7bbdbc02cfe2a2631d4aaf82d2f6e",
    "hatch16": "15c881b81b0307b30192049352a80137cd2df582c6ae005862f95c128b8103e2",
    "hatch17": "487dd4166b43cb13ee30903994807cfcbb21e0bd8f5d164a4caa8c734c4e5629",
    "hatch18": "294532371e2a11a7bd2684bd0a19b227b38244d0cd957b068524334b48aaf770",
    "hatch19": "3917225d8d200c4f1ee48d67c35917ac19c6a70738cf688fb5c2dacba6fa47a8",
    "hatch2": "d8145350547c06dd36e23c57ab5c51b537a95793a9d075cfb2eaf0620eeb6ab2",
    "hatch20": "40faa87a77e93d10f651191bc24b8f08ca679a9ccd11410c590150adb8dad858",
    "hatch21": "3e73d688e4ad4b392901001e1a3648672ca2deaef2f65d5d90c3d9cc36be3b3d",
    "hatch22": "0fbdfc37248199106a3fa25a41d4dea0fc80f9db6713912613b149f54c5ea614",
    "hatch23": "eb833cf514461d64df965f55545dc26f665fb35c0f03e06a55a2297062095e39",
    "hatch24": "ff94951e6882eb96898f05ce9d88c6d79b419ed89338fc4236e8e0ac994c5631",
    "hatch25": "629fcf74ef57be76f8c3c43ddcfefd7c6b1e833307f424ea733f31f124296dc1",
    "hatch26": "b6a66277cfa39173b51042d0a1ab0a07e5dab41178c0f3e3a14170530ddad564",
    "hatch27": "43312861573117ebc2fe9e9cae8ed04f3adb7f845a636ef9bf7273b489423a25",
    "hatch28": "b1f9e439581f6b5c117fcccd7f82bfa7bdc838fd46005079967ca24a1ec91a05",
    "hatch29": "710febcec2f5a4bba52b436e78ac82ce3e1fa1fe6ba673e8d8cc784056fd5802",
    "hatch3": "348918c54cf2dba04d1b594748896041915f024ec8de560bbbbf5f16ac5e5974",
    "hatch30": "b1862961a1ac1896327dcda7b2e569dc54a42bf8a31c0114186b2b361db3b979",
    "hatch31": "18dcd4c4a1824a62358d3481e9f7ab21a5b36323607c0f046a996f9e9c64a505",
    "hatch32": "5fc534ca490ac165f32288c4ea526fc105aefc6c3dd75acbca94dfdaae2e9b62",
    "hatch33": "b82b664bdb426476296a3437b09d03cded3661f037d3f8f95fbdc414b2152503",
    "hatch34": "c4a187134974c980480e339360d05ab316bbfdbcabc40d8d57c0c8ee185d3faf",
    "hatch35": "e8dbba89e22728ed160bc09b996805afa08845caeeafb00e29435ffc2dac28ce",
    "hatch36": "77b3f18d4c51eaa5a0d05b1a0c4b956289c3a728c66b545e942d04390b562819",
    "hatch37": "32f2249d7ecdeda2200e87f5890fdd545a535836071c363f82207b02cee56104",
    "hatch38": "b5972be66b86ead9c540f3dc688f57d4883d5fd66454270b4259a8a88e0c4470",
    "hatch39": "95eafb7388b83749f75e76a9b50874a982c46cf46e190015b42b82201af55002",
    "hatch4": "a7fddef35851cf0023be10a0ae0a2c75bf954f6edc7d35ad2567dcc4069f1e88",
    "hatch40": "77ec1971dc6795c981cd27ce0b9bfd393d28d312d6bc5631904221faf0476b69",
    "hatch41": "d592b481ca158283c994c35fa43a778e5683f143a20804ea1961890ddde83033",
    "hatch42": "b95978e6d66a5fdc2201cd4c7d53034d53c6ba32a9255df327695d150fa1497f",
    "hatch43": "8a073f70bba23668f996c0f1d3b501ab943fce17409760f69ad13d6bfadfca6c",
    "hatch44": "fa0c982e86e50f219db23012aae28c9243392b2c4b40d96afbc39c0df37f04e2",
    "hatch45": "503c8d2b2476cc271682b7ed68c9fba58ad56aac9fa319c76559b699e9acaad6",
    "hatch46": "526f2803c776118fa7e45dd9c7dae8ee3bab069aad5e44b81971623fdb901329",
    "hatch47": "1f7cd5240f56a2f5bd6fae439f517ead5726714f749d9591fa645bbd710278fd",
    "hatch48": "48e6fecd3e385f3ad45eee12487c14a81ec6d2b508fa43814d7a822989360e0a",
    "hatch49": "0506b30c6822f88d77984b869a131cd7b917c9268a0853e69f3be8f8c3f5cccb",
    "hatch5": "bc1372dfcfed858b10d644ce9bd2f4bbd967d18d9b07e62380337405659b2064",
    "hatch50": "79b0cc3ebb5dedca74232860e487fbb5db91beda6140b4b3332c1b5b87ff2e3f",
    "hatch51": "bdbe058cee67dd615a11feaca4948bcc62e456e2a940ff69375fe7f47c51713f",
    "hatch52": "0167bc91aee01f0589be761536d925222acfa83cd2b82a00a056f4d0902735df",
    "hatch6": "55c6e4b364a7e7bc389ef3a1d56571f1714664fa0b2643fd78c347843673a434",
    "hatch7": "4072af938d1b632fe6738e3b92f2d68cbc638a9121b97425a4bddfc054c401c0",
    "hatch8": "5a231daa4228647a8421b01c266012e9ed4d8e705f2a1c05957d7ca58e71ee2c",
    "hatch9": "de38d7113f6ad7bf5dbfd476e8ef2abcffe95304ee0d6da99168f28fb3e6e571",
    "origin_3_6": "17912e5a592be3d35a8e031e4ee4494e447cedc00ac1a46abc7f1c8f04f71157",
    "origin_m7_m4": "a6497f610ad549fc41caba9e458b8e63e2e2e48fcae9f208bf6c4931edabe903",
    "texture": "a771197b48b1c82294b25cb456213c91d26c971a175aaab6a09051d0e8678c62",
    "texture_flipxy": "0221066d28cf1b828d783241ea8176386e5dc45fcbcb25486bb5df69c56750a1",
    "texture_rot180": "57a5688b22a0b72dc2963e314095406131fdb600dc30f270c2a028162ef64d7e",
    "texture_x2": "65c7afad2454a9ee9e4785688b04134634593b612ea44a5514f5d9375a8ac8d7",
}
