--西南北区 峨嵋派 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld36 = GetByte(GetTask(36),1)
	if (GetFaction() == "峨嵋派") or (Uworld36 == 127) then
		Say("đệ tử bổn phái đều là nữ nhi mềm yếu, vì thế đa số các loại binh đao đều nhẹ nhàng linh hoạt", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh: binh khí môn phái chỉ bán cho tỷ muội đồng môn!")
	end
end;

function yes()
Sale(51)
end;

function no()
end;
