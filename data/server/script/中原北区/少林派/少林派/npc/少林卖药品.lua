--少林派 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld38 = GetByte(GetTask(38),2)
	if (GetFaction() == "少林派") or (Uworld38 == 127) then
		Say("Tuy nói võ công bổn phái tăng cường sức khỏe, nhưng cũng có lúc lâm bệnh, nên cũng cần các loại thuốc men.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh, thuốc của bổn phái chỉ bán cho đồng môn")
	end
end;

function yes()
Sale(71)
end;

function no()
end;
