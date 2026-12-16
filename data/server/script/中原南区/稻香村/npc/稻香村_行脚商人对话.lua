--description: 新手村_行脚商人
--author: wangzg	
--date: 2003/7/21
--update 2003/7/28 yuanlan


function main()
	UTask_world38=GetTask(66)
	if (UTask_world38 == 2) then
		Say("Muốn mua xạ hương không? Ta có thuốc danh tiếng chính tông đây, chỉ cần 200 lượng thôi! ", 2 ,"Mua/yes","Không mua/no")
	else	
		Talk(1,"","Làm Hành cước Thương nhân từ nam ra bắc thật không dễ, xem những hàng hoá trong tay ta đây, khó có thể kiếm được hàng tốt hơn!")
	end
end;

function yes()
	if (GetCash()<200) then
		Talk(1,"","Đợi ngươi có tiền rồi hãy đến tìm ta!")
	else
		Pay(200)
		AddEventItem(142)
		Msg2Player("Từ chỗ Hành tẩu thương nhân mua được Xạ Hương. ")
		AddNote("Từ chỗ Hành tẩu thương nhân mua được Xạ Hương. ")
	end
end

function no()
end
