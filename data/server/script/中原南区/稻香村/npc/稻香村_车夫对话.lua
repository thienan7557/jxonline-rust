CurStation = 13;
Include("\\Script\\Global\\station.lua");

function main(sel)
	if (GetLevel() < 5) then
		Talk(1, "", "Bên ngoài rất loạn lạc, xem bộ dạng không cản được gió của ngươi thì khó mà bảo toàn tính mạng! ");
		return
	end
	Say("Muốn đi xe không? ", 4, "Những nơi đã đi qua/WayPointFun", "Những thành thị đã đi qua/StationFun", "Trở lại địa điểm cũ/TownPortalFun", "Không cần đâu/OnCancel");
end;

function OnCancel()
	Say("Có tiền thì hãy quay lại nhé! ", 0);
end;
