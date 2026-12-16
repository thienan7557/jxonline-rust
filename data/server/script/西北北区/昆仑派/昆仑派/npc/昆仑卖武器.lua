--昆仑派 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld31 = GetByte(GetTask(31),2)
	if (GetFaction() == "昆仑派") or (Uworld31 == 127) then
		Say("Đệ tử của bổn phái chú trọng tu luyện đạo pháp bùa chú, đối với binh đao, võ công thì không được tinh thông lắm", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh: binh khí chỉ được bán cho đồng môn.")
	end
end;

function yes()
	Sale(75)
end;

function no()
end;
