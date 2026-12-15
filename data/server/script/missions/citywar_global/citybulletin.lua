--城市公告牌
function SayCityStatus()
	nCityID = GetCityArea();
	Say(GetCitySummary(nCityID) .. "\n" .. NW_GetSealInfo(), 0);
end;

function ManageCity()
	nCityID = GetCityArea();
	OpenCityManageUI(nCityID);
end;

function main()
	-- M-obj3: GetCityArea/GetCitySummary/NW_GetSealInfo/GetCityOwner/OpenCityManageUI are not implemented in this server; keep the no-manager branch.
	if GetCityArea then nCityID = GetCityArea() else nCityID = 0 end;
	if (nCityID >= 1 and nCityID <= 7) then
		TongName, MasterName = GetCityOwner(nCityID);
		if (MasterName == GetName()) then
			Say("Làm chức Thái Thú, bạn có muốn thiết đặt thuế mới không?", 2, "Muốn/ManageCity", "Không, ta chỉ muốn xem thông tin của thành thị. /SayCityStatus");
		else
			SayCityStatus();
		end;
	else
		Say("Khu vực không có quản lý. ", 0);
	end;
end;

