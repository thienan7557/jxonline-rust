--少林派 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld38 = GetByte(GetTask(38),2)
	if (GetFaction() == "少林派") or (Uworld38 == 127) then
		Say("Người xuất gia không thể xa hoa, các loại áo mũ này đều do các sư huynh đệ tự làm lấy.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh, trang bị của bổn phái chỉ bán cho đồng môn")
	end
end;

function yes()
Sale(70)
end;

function no()
end;
