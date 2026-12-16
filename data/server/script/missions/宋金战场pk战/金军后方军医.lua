--中原北区 宋金战场 金军重生点军医
--李欣 2004-10-14

function main(sel)
if (GetCurCamp() == 2) then
	SetFightState(0)
	Say("Tướng quân cần mua gì không?", 2, "Mua thuốc /yes", "Không mua/no")
else
	Talk(1,"","Nhìn mặt ngươi lấm la lấm lét! Muốn lừa gạt ta bán thần dược của đại Kim quốc cho ngươi à?")
end;
end;

function yes()
Sale(53)
end;

function no()
end;