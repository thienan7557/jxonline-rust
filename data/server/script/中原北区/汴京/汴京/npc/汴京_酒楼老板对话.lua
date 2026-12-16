--中原北区 汴京府 酒楼老板对话（少林50级任务）
-- Update: Dan_Deng(2003-10-25)

function main(sel)
	UTask_sl = GetTask(7)
	if (UTask_sl == 50*256+20) and (HaveItem(123) == 0) then		-- 50级任务进行中
		Say("Đệ nhất Thiêu Kê tửu đây! Kinh thành đệ nhất tửu đây! Chỉ có 500 lượng thôi!",2,"Mua/buy","Không màng /no")
	else
		Talk(1,"","Khách quan muốn uống rượu ư? Uống rượu thì được, nhưng ta nói trước, đến đây chỉ được uống rượu, không nói chuyện quốc sự. Nếu như muốn nói chuyện quốc sự thì xin mời đến nơi khác! ")
	end
end;

function buy()
	if (GetCash() >= 500) then
		Pay(500)
		AddEventItem(123)
		Msg2Player("Mua được một con gà nướng ở tửu lầu ")
		AddNote("Mua được một con gà nướng ở tửu lầu ")
	else
		Talk(1,"","Khách quan! Gửi con gà này ở đây! Xin hãy về mang tiền đến đã! ")
	end
end

function no()
end
