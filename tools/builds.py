"""Totals for every legal build (one path to tier 4, the others to tier 2) from data/v2; checks the owner's caps."""
import itertools
cats=[l.rstrip('\n').split(',') for l in open('data/v2/cats.csv') if l.strip() and not l.startswith('#') and not l.startswith('cat,')]
ups=[l.rstrip('\n').split('|') for l in open('data/v2/upgrades.csv') if l.strip() and not l.startswith('#') and not l.startswith('cat|')]
def total(c, b):
    t=[float(c[7]),float(c[8]),float(c[9]),float(c[3]),float(c[2])]
    for u in ups:
        if u[0]==c[0] and int(u[2])<=b[int(u[1])-1]:
            for k in range(5): t[k]+=float(u[3+k])
    return t
if __name__=="__main__":
    best=[0]*5; bad=[]
    for c in cats:
        base=float(c[2]) if c[2]!='99' else 0
        for top in range(3):
            b=[2,2,2]; b[top]=4
            t=total(c,b)
            for k in range(4):
                best[k]=max(best[k],t[k])
                if t[k]>20: bad.append((c[0],b,k,t[k]))
            if c[2]!='99':
                if t[4]-base>1.5 or t[4]>6: bad.append((c[0],b,'range',t[4]))
            print(c[0],b,t)
    print("max d,b,p,s:",best[:4],"problems:",bad or "none")
