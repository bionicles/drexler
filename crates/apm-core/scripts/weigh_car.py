#!/usr/bin/env python3
"""What each of the 27 parts of the car weighs, and what its body bears in a crash and on the road.

    uv run --python 3.11 --with numpy weigh_car.py

The shapes are those of `crates/apm-geom/src/products/car.rs`, written again for numpy: whoever changes them there has to change them here.
How full each kind of block is, and how heavy, is from `material.rs`. Prints the masses in the order in which the parts are placed, for
`carry.py`. Then it takes every cross-section of the body as that of a beam, and prints the hardest pull and push in frame and skin, for
`strategy/latch.rs`:

    crash   the brake in `crash.rs` stops the car straight. What lies behind a section pushes on it with its mass times the stop.
    side    one bank meets the wall. Try both sides because the sections need not be symmetric.
    road    a bump throws it up with three times its weight, and it hangs between its wheels.

The beam gives remote stresses. Local stresses at bearings and brake mounts need another model.
For bending of dissimilar materials see D. Roylance (2000), Stresses in Beams.
https://ocw.mit.edu/courses/3-11-mechanics-of-materials-fall-1999/96d839b02e4a6c63cf8031800e89cccd_MIT3_11F99_bstress.pdf
"""

import re
from pathlib import Path

import numpy as np

NOSE, AX, WHEEL, TRACK = 1.95, (-1.30, 1.30), .31, .735
AXLE, BEAR, ACROSS, PANEL = .040, .052, (.34, .67), .045
ROOF=[(-1.95,.80),(-1.72,.96),(-1.1,1.17),(-.35,1.30),(.12,1.25),(.62,1.06),(1.05,.83),(1.6,.69),(1.95,.50)]
SILL=[(-1.95,.44),(-1.65,.24),(-1.3,.17),(1.35,.17),(1.75,.22),(1.95,.34)]
PLAN=[(-1.95,.62),(-1.6,.76),(-1.1,.85),(0,.84),(1.1,.84),(1.6,.76),(1.95,.52)]
TAPER=[(0,.95),(.30,1.),(.66,1.),(.80,.965),(1.32,.66)]
def curve(k):
    kx,ky=np.array(k,float).T; s=np.diff(ky)/np.diff(kx); m=np.empty(len(kx)); m[0]=s[0]; m[-1]=s[-1]
    for i in range(1,len(kx)-1): m[i]=0 if s[i-1]*s[i]<=0 else 2/(1/s[i-1]+1/s[i])
    def f(x):
        x=np.clip(x,kx[0],kx[-1]); i=np.clip(np.searchsorted(kx,x,side='right')-1,0,len(kx)-2); h=kx[i+1]-kx[i]; t=(x-kx[i])/h
        return (2*t**3-3*t**2+1)*ky[i]+(t**3-2*t**2+t)*h*m[i]+(3*t**2-2*t**3)*ky[i+1]+(t**3-t**2)*h*m[i+1]
    return f
roof,sill,plan,taper=map(curve,(ROOF,SILL,PLAN,TAPER))
def smin(a,b,k): h=np.maximum(0,1-abs(a-b)/k); return np.minimum(a,b)-.25*h*h*k
def smax(a,b,k): return -smin(-a,-b,k)
def box(x,y,z,lo,hi,r=0):
    c=[(a+b)/2 for a,b in zip(lo,hi)]; h=[(b-a)/2-r for a,b in zip(lo,hi)]
    q=[abs(p-ci)-hi_ for p,ci,hi_ in zip((x,y,z),c,h)]
    return np.sqrt(sum(np.maximum(v,0)**2 for v in q))+np.minimum(np.maximum.reduce(q),0)-r
def rodz(x,y,z,cx,cy,cz,R,hl,r=0):
    q0=np.hypot(x-cx,y-cy)-R+r; q1=abs(z-cz)-hl+r
    return np.hypot(np.maximum(q0,0),np.maximum(q1,0))+np.minimum(np.maximum(q0,q1),0)-r
def limb(x,y,z,a,b,ra,rb):
    a=np.array(a,float); d=np.array(b,float)-a; t=np.clip(((x-a[0])*d[0]+(y-a[1])*d[1]+(z-a[2])*d[2])/(d@d),0,1)
    return np.sqrt((x-a[0]-d[0]*t)**2+(y-a[1]-d[1]*t)**2+(z-a[2]-d[2]*t)**2)-(ra+(rb-ra)*t)
U=lambda *s: np.minimum.reduce(s)
def material(x,y,z, moving=False):
    """Index of the winning solid's material at each point, '' outside. Later solids win."""
    az=abs(z)
    body=smax(smax(smax((y-roof(x))*.88,(az-plan(x)*taper(y))*.93,.20),sill(x)-y,.12),abs(x)-NOSE,.16)
    wells=U(*[rodz(x,y,az,ax,WHEEL,TRACK+.04,WHEEL+.06,.16,.03) for ax in AX])
    turning=np.maximum(np.sqrt((x-AX[1])**2+(y-WHEEL)**2+(az-TRACK)**2)-.34,(TRACK-.24)-az)
    wells=np.minimum(wells,turning)
    cabin=np.maximum(body+PANEL+.03,box(x,y,z,(-1.02,.42,-.80),(.80,1.40,.80),.10))
    hull=np.maximum(body,-wells)
    shell=np.maximum(hull,-(body+PANEL))
    axl=lambda R,f,t: U(*[rodz(x,y,az,ax,WHEEL,.5*(f+t),R,.5*(t-f)) for ax in AX])
    core=np.maximum.reduce([hull,body+PANEL,-cabin,-axl(BEAR,.36,.7)])
    sides=smax(smax(.80+.02*x-y,y-(roof(x)-.095),.05),abs(x+.20)-1.02,.08); sides=np.maximum(sides,-box(x,y,z,(-.44,.7,-.9),(-.36,1.4,.9)))
    can=smax(smax(az-(.84*taper(y)-.11),abs(x+.29)-1.24,.12),.86-y,.04); can=np.maximum(can,-box(x,y,z,(-.47,.7,-.9),(-.37,1.4,.9)))
    glaze=smin(sides,can,.001)
    lamp=np.minimum(box(x,y,az,(1.52,.555,.22),(2.,.615,.90),.025),box(x,y,z,(-2.,.70,-.70),(-1.80,.745,.70),.02))
    cams=box(x,y,az,(-.44,.83,.5),(-.36,.93,.9))
    handles=box(x,y,az,(-.08,.756,.74),(.08,.80,.86))
    bat=U(*[box(x,y,z,(-.86+.3*n,.215,-.62),(-.86+.3*n+.275,.365,.62),.02) for n in range(6)]); bat=np.maximum(bat,-wells)
    def line(side,e,over):
        zz=.12*side; H=.36; r=lambda a,b: limb(x,y,z,a,b,.014,.014)
        return U(r((e[0],H,zz),(e[1],H,zz)),r((.9,H,zz),(.9,.52,zz)),*[r((q,H,zz),(q,over,zz)) for q in e if over!=H],*[r((q,over,zz),(q,over,-1.6*zz)) for q in e])
    cab=np.minimum(line(1.,(AX[0]-.08,AX[1]+.08),.36),line(-1.,(AX[0]+.07,AX[1]-.07),.43))
    mot=U(*[rodz(x,y,az,ax,WHEEL,.19,.15,.17,.03) for ax in AX])
    comp=box(x,y,z,(.78,.50,-.27),(1.02,.64,.27),.03)
    sx,sz=x-.12,az-.33
    squab=box(sx,y,sz,(-.50,.42,-.23),(.04,.55,.23),.05)
    c,s=np.cos(.34),np.sin(.34); bx,by=sx+.55,y-.665; rx,ry=c*bx+s*by,-s*bx+c*by
    back=box(rx,ry,sz,(-.07,-.215,-.22),(.07,.215,.22),.055)
    seat=smin(smin(squab,back,.06),box(sx,y,sz,(-.70,.64,-.36),(-.60,.74,.50),.02),.02)
    dash=smin(box(x,y,z,(.52,.70,-.70),(.86,.82,.70),.04),box(x,y,z,(-.62,.40,-.07),(.70,.73,.07),.03),.08)
    def rim(ax):
        X,Y,Z=x-ax,y-WHEEL,az-TRACK
        disc=rodz(X,Y,Z,0,0,0,WHEEL-.075,.075,.015); R=np.hypot(X,Y)
        slots=[]
        for i in range(7):
            an=2*np.pi*i/7; c_,s_=np.cos(an),np.sin(an); px,py=c_*X+s_*Y,-s_*X+c_*Y
            slots.append(np.where((abs(px)<.05)&(py>.08)&(py<.25),limb(px,py,0*px,(0,.115,0),(0,.195,0),.026,.045),1.))
        dish=rodz(X,Y,Z,0,0,.085,.215,.03,.01)
        return smin(np.maximum(disc,-U(*slots,dish)),rodz(X,Y,Z,0,0,0,.05,.085,.01),.01)
    rims=U(*[rim(ax) for ax in AX]); hubs=U(*[rodz(x,y,az,ax,WHEEL,TRACK,.06,.2) for ax in AX])
    tyres=U(*[np.maximum(rodz(x,y,az,ax,WHEEL,TRACK,WHEEL,.105,.045),-rodz(x,y,az,ax,WHEEL,TRACK,WHEEL-.075,.2)) for ax in AX])
    m=np.zeros(x.shape,int)
    def put(d,k): m[d<0]=k
    put(core,1)
    sh=shell<0; m[sh]=2; m[sh&(glaze<0)]=3; m[sh&(lamp<0)]=10; m[sh&(cams<0)]=7
    shaft = axl(AXLE,*ACROSS)
    put(handles,7); put(bat,5); put(cab,8); put(mot,6); put(shaft,1); put(comp,7); put(seat,9); put(dash,1)
    r_=rims<0; m[r_]=1; m[r_&(hubs<0)]=7
    put(tyres,4)
    if moving:
        turns = ((shaft < 0) & (comp >= 0) & (seat >= 0) & (dash >= 0)) | r_ | (tyres < 0)
        return m, turns
    return m
# The shape indices above are one-based, leaving zero for empty space.
CORE = Path(__file__).resolve().parents[1] / "src"
catalogue = (CORE / "material.rs").read_text().split("pub const MATERIALS:")[1]
DIAMOND = float(re.search(r"density: ([\d.e]+)", catalogue)[1])
ELASTIC = float(re.search(r"modulus: ([\d.e]+)", catalogue)[1])
NAMES = ["", "Frame", "Skin", "Window", "Tread", "Battery", "Motor", "Computer", "Conductor", "Cushion", "Lamp"]


def density(name):
    diamond = re.search(r"diamond\(MaterialId::"+name+r",.*?, ([0-9.]+)\)", catalogue)
    if diamond:
        return DIAMOND * float(diamond[1])
    entry = catalogue.split("id: MaterialId::"+name+",")[1].split("}")[0]
    return float(re.search(r"density: ([\d.e]+)", entry)[1])*float(re.search(r"fill: ([\d.e]+)", entry)[1])


RHO = np.array([0.] + [density(name) for name in NAMES[1:]])


def slabs(step=0.01, moving=False):
    """Slice by slice from back to front: what is where, and what it weighs, kg."""
    xs, ys, zs = (np.arange(a + step / 2, b, step) for a, b in ((-1.96, 1.96), (-0.01, 1.34), (-0.9, 0.9)))
    y, z = np.meshgrid(ys, zs, indexing="ij")
    for x in xs:
        kinds, turns = material(np.full(y.shape, x), y, z, True)
        slab = (x, y, z, kinds, RHO[kinds] * step**3)
        yield (*slab, turns) if moving else slab


def parts(car):
    """Mass and centre of mass in placement order. Split cells on the design cuts."""
    result = np.zeros((27, 4))
    for x, y, z, _, mass, *_ in car:
        row = np.digitize(y, (0.63, 0.935))
        col = 2 - np.searchsorted([-.65, .65], x)
        cell = 9 * row + 3 * col + np.where(abs(z) < .29, 0, np.where(z < 0, 1, 2))
        for n, value in enumerate((mass, mass*x, mass*y, mass*z)):
            result[:, n] += np.bincount(cell.ravel(), value.ravel(), 27)
    return result[:, 0], result[:, 1:] / result[:, :1]


def main():
    step = 0.01
    car = list(slabs(step, True))
    loads, centres = parts(car)
    print(f"{loads.sum():.2f} kg:", loads.round(2))
    print("centres, m", centres.round(4))

    # At each axle apply the force and couple of both wheels and shafts. Keep their
    # actual squared distances in the yaw inertia, including the spread around the hub.
    xs = np.array([x for x, *_ in car])
    moments = np.zeros((len(car), 5))
    for n, (x, y, z, _, mass, turns) in enumerate(car):
        axle = AX[int(x > 0)]
        at = np.searchsorted(xs, axle)
        for index, m in [(n, mass * ~turns), (at, mass * turns)]:
            moments[index] += [m.sum(), m.sum()*x, (m*y).sum(), (m*(z*z+x*x)).sum(), (m*turns).sum()]
    mass, first, high, square, wheels = moments.cumsum(axis=0).T
    assert np.isclose(loads.sum(), mass[-1])
    middle = first[-1] / mass[-1]
    turning = square[-1] - mass[-1] * middle**2
    print(f"rotating {wheels[-1]:.2f} kg, yaw inertia {turning:.3f} kg m²")
    # Use the largest friction in the design range. Read dimensions from the brake.
    source = (CORE / "crash.rs").read_text()
    def number(key):
        return float(re.search(key + r"([0-9.e+-]+)", source)[1])
    radius, length = number(r"tube: \["), number(r"collar: \[.*?, ")
    brake = number("tubes: ") * 2*np.pi*radius*length * number("pressure: ") * number("HIGH: f64 = ") * number("JOLT: f64 = ")
    aside, weight = number("OFFSET: f64 = "), 3*9.81*mass[-1]
    print(f"peak brake {brake:.0f} N")
    stiff = np.zeros(11)
    # Open truss in material::Lattice. Only frame, skin and lamp panels carry load.
    solid = [1, 2, 10]
    stiff[solid] = ELASTIC * (RHO[solid]/DIAMOND) / 9
    for load in ("crash", "side", "mirror", "road"):
        most = dict.fromkeys(((kind, way) for kind in (1, 2) for way in ("pull", "push")), 0.0)
        for n, (x, y, z, kinds, _, turns) in enumerate(car):
            if abs(x) > 1.75:
                continue
            bears = stiff[kinds] * ~turns * step**2
            # Centre the load mass on the track as in crash.rs. A section's
            # stiffness centre can be off that line, even in a straight stop.
            level = (bears * y).sum() / bears.sum()
            centre = (bears * z).sum() / bears.sum()
            force = {"crash": brake, "side": brake / 2, "mirror": brake / 2, "road": 0}[load] * mass[n] / mass[-1]
            up, across = force * (high[n] / mass[n] - level), 0.0
            if load in ("side", "mirror"):
                bank = aside if load == "side" else -aside
                across = brake / 2 * bank / turning * (square[n] - (middle+x)*first[n] + x*middle*mass[n])
            if load == "road":
                reactions = [(a, weight * (1 + middle/a) / 2) for a in AX]
                up = sum(f * max(0, x - a) for a, f in reactions) - 3 * 9.81 * (mass[n]*x - first[n])
            # Choose both curvatures together so axial stress gives both moments.
            dy, dz = y - level, z - centre
            cross = (bears * dy * dz).sum()
            inertia = [[(bears * dy**2).sum(), cross], [cross, (bears * dz**2).sum()]]
            a, b = np.linalg.solve(inertia, [-up, across + force * centre])
            strain = -force / bears.sum() + a * dy + b * dz
            assert np.allclose([(bears * strain * q).sum() for q in (1, dy, z)], [-force, -up, across], atol=1e-7)
            for kind in (1, 2):
                here = (strain * stiff[kind])[(kinds == kind) & ~turns]
                if len(here):
                    most[kind, "pull"] = max(most[kind, "pull"], here.max())
                    most[kind, "push"] = max(most[kind, "push"], -here.min())
        print(f"{load:6}", ", ".join(f"{NAMES[kind]} {way} {pascals / 1e6:.5f} MPa" for (kind, way), pascals in most.items()))


if __name__ == "__main__":
    main()
