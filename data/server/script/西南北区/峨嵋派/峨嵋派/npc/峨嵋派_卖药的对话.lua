--西南北区 峨嵋派 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮
-- T2-sects: cắt Include/hook sự kiện xuân 2008 findnpctask (allbrother_0801_*, cần GetLocalDate chưa cài)
function main(sel)
	Uworld36 = GetByte(GetTask(36),1)
	if (GetFaction() == "峨嵋派") or (Uworld36 == 127) then
		Say("thảo dược trên núi Nga Mi rất nhiều, đệ tử bổn phái dùng những loại thảo dược này để làm ra nhiều thần dược trị thương. ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh: Dược phẩm môn phái chỉ bán cho tỷ muội đồng môn!")
	end
end;

function yes()
Sale(53)
end;

function no()
end;
