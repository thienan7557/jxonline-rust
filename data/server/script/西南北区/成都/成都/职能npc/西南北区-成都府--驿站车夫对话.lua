--西南北区 成都府 驿站车夫对话 (port từ server1, chỉ giữ lõi menu trạm)

CurStation = 2;
Include("\\Script\\Global\\station.lua");

function main(sel)
	Say("Thật chán quá, đợi cả ngày rồi cũng không có ai đi xe, tên nhóc kia muốn đi đâu? ", 4, "Những nơi đã đi qua/WayPointFun", "Những thành thị đã đi qua/StationFun", "Trở lại địa điểm cũ/TownPortalFun", "Không cần đâu/OnCancel");
end;

function OnCancel()
	Say("Có tiền thì hãy quay lại nhé! ", 0);
end;
