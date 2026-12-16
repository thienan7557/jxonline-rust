CurStation = 4;
Include("\\Script\\Global\\station.lua");

function main(sel)
	Say("Muốn ngồi xe đi đâu? ", 4, "Những nơi đã đi qua/WayPointFun", "Những thành thị đã đi qua/StationFun", "Trở lại địa điểm cũ/TownPortalFun", "Không cần đâu/OnCancel");
end;

function OnCancel()
	Say("Có tiền thì hãy quay lại nhé! ", 0);
end;
