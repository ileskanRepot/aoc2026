from collections import deque
from heapq import heappush, heappop
from sys import setrecursionlimit
from time import time
setrecursionlimit(int(1e6))

ROBOT = "@"
SAFE = "S"
CRYSTAL = "#"

def isInPaths(coord ,paths):
  for ii, path in enumerate(paths):
    if coord in path:
      return True
  return False

def printMap(data, paths=[]):
  for yy, row in enumerate(data):
    for xx, ch in enumerate(row):
      if isInPaths((xx,yy), paths) is not False:
        print("\033[31m", end="")
      print(f"{ch}\033[0m", end="")
    print()

def getCol(_coord, spots):
  for spot in spots:
    for coord in spot:
      if coord == _coord: return True
  return False

colors = [f"\033[4{ii}m" for ii in range(1, 10)]
def printChecked(data, count, ww, hh, checked=[]):
  lis = [[] for _ in range(100)]
  for costEntry in checked:
    cost = checked[costEntry]
    lis[cost].append(intToPosArr(costEntry, count, ww, hh))
  # checkedList = [(intToPosArr(entry, count, ww, hh), checked[entry]) for entry in checked]
  print(lis)
  for ii, costEntry in enumerate(lis):
    print(f"Cost {ii}")
    print(costEntry)
    for entry in costEntry:
      for yy, row in enumerate(data):
        for xx, ch in enumerate(row):
          if (xx, yy) in entry:
            print(colors[0], end="")
          print(f"{ch}\033[0m", end="")
        print()

def findThis(data, search):
  robots = []
  for yy, row in enumerate(data):
    for xx, ch in enumerate(row):
      if ch == search: robots.append((xx,yy))
  return robots

dire = tuple([(1,0), (0,1), (-1,0), (0,-1)])
def checkRobot(data, path, checked, xx, yy):
  if data[yy][xx] == SAFE: 
    return 0

  mi = int(1e9)
  for dx, dy in dire:
    if checked[yy+dy][xx+dx]: continue
    if data[yy+dy][xx+dx] == CRYSTAL: continue
    
    checked[yy+dy][xx+dx] = True
    ret = checkRobot(data, path, checked, xx+dx, yy+dy)
    checked[yy+dy][xx+dx] = False
    if ret < mi: 
      path[(xx+dx, yy+dy)] = (xx,yy)
      mi = ret
  return mi+1

def checkMap(data):
  robots = findThis(data, ROBOT)
  safes = findThis(data, SAFE)
  su = 0
  checked = [[False for _ in line] for line in data]
  path = {}
  for robX, robY in robots:
    checked[robY][robX] = True
    ret = checkRobot(data, path, checked, robX, robY)
    su += ret

  paths = [None for _ in safes]
  for ii, safe in enumerate(safes):
    tmp = safe
    realPath = []
    while tmp in path:
      realPath.append(tmp)
      tmp = path[tmp]
    realPath.append(tmp)
    # print(len(realPath), realPath)
    paths[ii] = realPath[::-1]

  return su, paths

def pathToInst(path):
  instArr = [None for _ in range(len(path)-1)]
  for ii in range(len(path)-1):
    x1, y1 = path[ii+1]
    x0, y0 = path[ii]
    instArr[ii] = tuple([x1-x0, y1-y0])
  return instArr

def posToInt(xx,yy,ww,hh):
  return yy*ww+xx
def posArrToInt(posArr,ww,hh):
  su = 0
  for xx, yy in posArr:
    su *= ww*hh
    robotCoordEncoded = posToInt(xx,yy,ww,hh)
    su += robotCoordEncoded
  return su
def intToPosX(posNum, index, ww,hh):
  pos = (posNum//pow(ww*hh, index))%(ww*hh)
  xx = pos%ww
  # yy = pos//ww
  return xx
def intToPosY(posNum, index, ww,hh):
  pos = (posNum//pow(ww*hh, index))%(ww*hh)
  # xx = pos%ww
  yy = pos//ww
  return yy
def intToPos(posNum, index, ww,hh):
  pos = (posNum//pow(ww*hh, index))%(ww*hh)
  xx = pos%ww
  yy = pos//ww
  return (xx,yy)
def intToPosArr(posNum, count, ww,hh):
  return [intToPos(posNum, ii, ww, hh) for ii in range(count)][::-1]

def rec(data, checked, robotPosInt, roboCount, ww, hh):
  # print(f"{checked[robotPosInt]=}")
  # printMap(data, [robotPos])
  # print(" --- ")
  for dx, dy in dire:
    robotPos = intToPosArr(robotPosInt, roboCount, ww, hh)
    # print(f"{robotPos=}")
    for ii in range(len(robotPos)):
      xx, yy = robotPos[ii]
      if data[yy+dy][xx+dx] == "#": robotPos[ii] = (xx, yy)
      else:                         robotPos[ii] = (xx+dx, yy+dy)
    robotInt = posArrToInt(robotPos, ww, hh)
    if robotInt in checked and checked[robotInt] < checked[robotPosInt]+1: continue  
    checked[posArrToInt(robotPos, ww, hh)] = checked[robotPosInt]+1
    # print(robotPos)
    rec(data, checked, robotInt, roboCount, ww, hh)

def iteHeap(data, checked, robotPosInit, winPos, roboCount, ww, hh):
  toCheck = []
  heappush(toCheck, (0, robotPosInit))
  last = -1
  while toCheck:
    cost, robotPosStart = heappop(toCheck)
    # print(cost, robotPosInt)
    if cost != last: 
      last = cost
      print(cost, len(checked), len(toCheck))
    for dx, dy in dire:
      # robotPos = intToPosArr(robotPosStart, roboCount, ww, hh)
      tmpRoboPos = robotPosStart
      for ii in range(roboCount):
        # xx, yy = robotPos[ii]
        _xx = intToPosX(robotPosStart, roboCount-ii-1, ww, hh)
        _yy = intToPosY(robotPosStart, roboCount-ii-1, ww, hh)
        # if xx != _xx and yy == _yy:
        #   print(xx, _xx)
        #   print("DA fuq")
        if data[_yy+dy][_xx+dx] != "#": 
          # robotPos[ii] = (xx+dx, yy+dy)
          tmpRoboPos += (dy*ww+dx)*pow(ww*hh, (roboCount-ii-1))
        # else:
          # robotPos[ii] = (xx, yy)
                    
      # robotInt = posArrToInt(robotPos, ww, hh)
      # if robotInt != tmpRoboPos:
      #   print(f"WRONG")
      #   print(f"Start   {intToPosArr(robotPosStart, roboCount, ww, hh)}")
      #   print(f"Correct {robotPos}")
      #   print(f"My      {intToPosArr(tmpRoboPos, roboCount, ww, hh)}")
        # print(f"WROGN {robotPos=} {robotInt=} {tmpRoboPos=} {robotPosInt=} {intToPosArr(tmpRoboPos, roboCount, ww, hh)=}")
      if (tmpRoboPos in checked and checked[tmpRoboPos] <= checked[robotPosStart]+1) or robotPosStart == tmpRoboPos: continue
      # print(robotPos) 
      checked[tmpRoboPos] = checked[robotPosStart]+1
      if winPos == tmpRoboPos: return
      heappush(toCheck, (cost+1, tmpRoboPos))

def doMap(data):
  cost, paths = checkMap(data)
  print([len(path) for path in paths])
  # print(len(max(paths)))
  exit()
  # printMap(data, paths)
  # instArrs = [deque(pathToInst(path)) for path in paths]
  checked = {}
  height = len(data)
  width = len(data[0])
  # print(f"({width}, {height})")
  robots = findThis(data, ROBOT)
  safes = findThis(data, SAFE)
  roboCount = len(robots)
  checked[posArrToInt(robots, width, height)] = 0
  # print(data, checked)
  iteHeap(
    data,
    checked,
    posArrToInt(robots, width, height),
    posArrToInt(safes, width, height),
    roboCount,
    width,
    height)
  # print(robots, robotsNum, robotsArr)
  # printChecked(data, roboCount, width, height, checked)

  print(checked[posArrToInt(safes, width, height)])
  return checked[posArrToInt(safes, width, height)]

fname = "input/day10small.txt"
fname = "input/day10.txt"
with open(fname, "r") as ff:
  li = ff.read()

  maps = [tuple([tuple([ch for ch in line]) for line in data.split("\n")]) for data in li.split("\n\n")]


ii = 1
t0 = time()
ret = doMap(maps[ii])
t1 = time()
print(f"Ans to {ii} is {ret} and took {t1-t0:.2f}s")

exit()

mult = 1
for ii, data in enumerate(maps):
  # printMap(maps[1])
  ret = doMap(data)
  mult *= ret
  # break


print(mult)