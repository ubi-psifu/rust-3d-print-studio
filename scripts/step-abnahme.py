"""Unabhängiger STEP-Rundlauf des Referenzzylinders mit Open CASCADE."""
import argparse
import itertools
import math
from pathlib import Path
import tempfile

from OCP.BRep import BRep_Tool
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.gp import gp_Pnt
from OCP.TopAbs import TopAbs_IN, TopAbs_OUT
from OCP.BRepAdaptor import BRepAdaptor_Surface
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepGProp import BRepGProp
from OCP.GeomAbs import GeomAbs_Cylinder, GeomAbs_Plane
from OCP.GProp import GProp_GProps
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_AsIs, STEPControl_Reader, STEPControl_Writer
from OCP.TopAbs import TopAbs_FACE, TopAbs_SHELL, TopAbs_SOLID, TopAbs_VERTEX
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS


def parts(shape, kind):
    explorer = TopExp_Explorer(shape, kind)
    while explorer.More():
        yield explorer.Current()
        explorer.Next()


def check(path, model):
    reader = STEPControl_Reader()
    assert reader.ReadFile(str(path)) == IFSelect_RetDone
    assert reader.TransferRoots() == 1
    shape = reader.OneShape()
    assert len(list(parts(shape, TopAbs_SOLID))) == 1
    shell, = parts(shape, TopAbs_SHELL)
    assert BRep_Tool.IsClosed_s(shell) and BRepCheck_Analyzer(shape).IsValid()
    faces = [BRepAdaptor_Surface(TopoDS.Face_s(f)) for f in parts(shape, TopAbs_FACE)]
    if model in ("winkelprofil", "verjuengt"):
        tapered = model == "verjuengt"
        assert len(faces) == 8 and all(f.GetType() == GeomAbs_Plane for f in faces)
        props = GProp_GProps()
        BRepGProp.VolumeProperties_s(shape, props)
        assert abs(props.Mass() - (2240. if tapered else 3840.)) < 1e-5
        caps = []
        for face in parts(shape, TopAbs_FACE):
            plane = BRepAdaptor_Surface(TopoDS.Face_s(face)).Plane()
            x, _, z = plane.Axis().Direction().Coord()
            if abs(.5*x + math.sqrt(3)/2*z) > 1 - 1e-8:
                BRepGProp.SurfaceProperties_s(face, props)
                caps.append(props.Mass())
        assert len(caps) == 2 and math.dist(sorted(caps), [80. if tapered else 320., 320.]) < 1e-6
        solid, = parts(shape, TopAbs_SOLID)
        corners = [BRep_Tool.Pnt_s(TopoDS.Vertex_s(v)).Coord() for v in parts(shape, TopAbs_VERTEX)]
        def placed(x, y, z):
            # Mittelwert der sechs Ausgangsecken in der lokalen Profilebene.
            factor = 1. - z/24. if tapered else 1.
            x = 40./3 + (x-40./3)*factor
            y = 26./3 + (y-26./3)*factor
            return (100.+math.sqrt(3)/2*x+.5*z, 120.+y, 15.-.5*x+math.sqrt(3)/2*z)

        expected = [placed(x, y, z) for x,y in [(0,0),(30,0),(30,6),(10,6),(10,20),(0,20)]
                    for z in (0,12)]
        assert all(min(math.dist(p,q) for q in corners) < 1e-7 for p in expected)
        assert all(min(math.dist(p,q) for q in expected) < 1e-7 for p in corners)
        for z in (0.1, 6., 11.9):
            for x, y, state in [(29.9, 5.9, TopAbs_IN), (9.9, 19.9, TopAbs_IN),
                                (10.1, 6.1, TopAbs_OUT), (-.1, 1., TopAbs_OUT)]:
                point = gp_Pnt(*placed(x, y, z))
                assert BRepClass3d_SolidClassifier(solid, point, 1e-7).State() == state
        return shape
    if model in ("bohrquader", "quader"):
        check_box(shape, faces, model == "bohrquader")
        return shape
    tube = model == "rohr"
    assert len(faces) == (4 if tube else 3)
    sides = sorted((f.Cylinder() for f in faces if f.GetType() == GeomAbs_Cylinder),
                   key=lambda side: side.Radius())
    radii = [4., 7.] if tube else [7.]
    assert len(sides) == len(radii)
    expected = (0.5, 0., math.sqrt(3.) / 2)
    for side, radius in zip(sides, radii):
        assert math.dist(side.Axis().Direction().Coord(), expected) < 1e-8
        assert abs(side.Radius() - radius) < 1e-7
        assert side.Axis().Location().Distance(sides[-1].Axis().Location()) < 1e-7
    ends = [f.Plane().Location().Coord() for f in faces if f.GetType() == GeomAbs_Plane]
    assert len(ends) == 2
    ends.sort(key=lambda p: sum(a*b for a,b in zip(p, expected)))
    assert math.dist(ends[0], (100., 120., 9.)) < 1e-7
    assert abs(math.dist(*ends) - 19.) < 1e-7
    solid, = parts(shape, TopAbs_SOLID)
    for height in (0.1, 9.5, 18.9):
        center = [v + height * a for v, a in zip(ends[0], expected)]
        for offset, state in [(0., TopAbs_OUT if tube else TopAbs_IN), (5., TopAbs_IN), (8., TopAbs_OUT)]:
            x, y, z = center
            point = gp_Pnt(x, y + offset, z)
            assert BRepClass3d_SolidClassifier(solid, point, 1e-7).State() == state
    props = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, props)
    assert abs(props.Mass() - math.pi * (49 - (16 if tube else 0)) * 19) < 1e-5
    return shape


def check_box(shape, faces, bored):
    assert len(faces) == (7 if bored else 6)
    planes = [f.Plane() for f in faces if f.GetType() == GeomAbs_Plane]
    assert len(planes) == 6
    origin = (100., 120., 9.)
    x_axis = (math.sqrt(3) / 2, 0., -.5)
    y_axis = (0., 1., 0.)
    z_axis = (.5, 0., math.sqrt(3) / 2)
    if bored:
        cylinder, = [f.Cylinder() for f in faces if f.GetType() == GeomAbs_Cylinder]
        assert abs(cylinder.Radius() - 4.) < 1e-7
        assert math.dist(cylinder.Location().Coord(), origin) < 1e-7
        assert math.dist(cylinder.Axis().Direction().Coord(), z_axis) < 1e-8
    for axis, bounds in [(x_axis, [-12., 12.]), (y_axis, [-8., 8.]), (z_axis, [0., 19.])]:
        offsets = []
        for plane in planes:
            normal = plane.Axis().Direction().Coord()
            if abs(sum(n*a for n, a in zip(normal, axis))) > 1 - 1e-8:
                offsets.append(sum((p-o)*a for p, o, a in zip(plane.Location().Coord(), origin, axis)))
        assert len(offsets) == 2 and math.dist(sorted(offsets), bounds) < 1e-7
    solid, = parts(shape, TopAbs_SOLID)
    center = TopAbs_OUT if bored else TopAbs_IN
    samples = [(0., 0., center), (3.9, 0., center), (4.1, 0., TopAbs_IN),
               (12.1, 0., TopAbs_OUT), (0., 8.1, TopAbs_OUT)]
    samples.extend((x, y, TopAbs_IN) for x, y in itertools.product((-11.9, 11.9), (-7.9, 7.9)))
    for z in (0.1, 9.5, 18.9):
        for x, y, state in samples:
            point = gp_Pnt(*(o+x*i+y*j+z*k for o,i,j,k in zip(origin,x_axis,y_axis,z_axis)))
            assert BRepClass3d_SolidClassifier(solid, point, 1e-7).State() == state
    props = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, props)
    assert abs(props.Mass() - (24*16 - (math.pi*4**2 if bored else 0))*19) < 1e-5


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("path", type=Path)
    group = parser.add_mutually_exclusive_group()
    for model in ("rohr", "bohrquader", "quader", "winkelprofil", "verjuengt"):
        group.add_argument("--" + model, dest="model", action="store_const", const=model)
    args = parser.parse_args()
    original = check(args.path, args.model)
    with tempfile.TemporaryDirectory() as directory:
        target = Path(directory) / "Rundlauf.step"
        writer = STEPControl_Writer()
        assert writer.Transfer(original, STEPControl_AsIs) == IFSelect_RetDone
        assert writer.Write(str(target)) == IFSelect_RetDone
        check(target, args.model)
    print("STEP-Rundlauf bestanden:", args.model or "Vollzylinder")
