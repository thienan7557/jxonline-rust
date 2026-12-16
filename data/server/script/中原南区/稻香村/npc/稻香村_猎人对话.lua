--description: 新手村_猎人
--author: wangzg	
--date: 2003/7/21
--update 2003/7/28 yuanlan

function main()
	UTask_world38=GetTask(66)
	if (UTask_world38==2) then
		Say("Số của ta gần đây không tệ, cách đây không lâu lên núi săn được 1 con mãnh hổ, xương con hổ này có thể là dược liệu quý, ta muốn 150 lượng bạc.", 2 ,"Mua/yes","Không mua/no")
	else	
		Say("Trong số những người đi săn ở vùng này, ta xưng thứ hai không ai dám xưng thứ nhất! ",0)	
	end
end;

function yes()
	if (GetCash() < 150) then
		Talk(1,"","Đợi có tiền rồi ngươi hãy đến tìm ta!")
	else
		Pay(150)
		AddEventItem(185)
		Msg2Player("Từ chỗ thợ săn mua xương Hổ. ")
		AddNote("Từ chỗ thợ săn mua xương Hổ. ")
	end
end;

function no()
end
	
