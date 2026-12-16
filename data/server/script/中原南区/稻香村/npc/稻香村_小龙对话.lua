--description: 新手村_小龙
--author: wangzg	
--date: 2003/7/22
--update 2003/7/28 yuanlan
--Update: Dan_Deng(2003-08-07)
-- Update: Dan_Deng(2003-09-09) 修改装备属性生成方式


function main()
	UTask_world45=GetTask(73)
	if (UTask_world45 == 1) then
		Talk(4, "Fpay", "Cháu là Tiểu Long? Chị cháu đang tìm đó, mau về đi!", "Ta chưa muốn về, tỷ tỷ cho cháu 10 lượng bạc bảo ta mua kẹo, nhưng đã cháu làm mất tiền rồi, tỷ sẽ mắng cháu thôi","Cháu tìm xung quanh rất lâu, cũng không tìm được 10 lượng vàng, hu hu hu!.....","Cháu đừng lo, ta cho cháu 10 lượng!")
	else
		Talk(1,"","Tỷ rất tốt với ta, nhưng ta rất sợ tỷ ấy!")
	end
end

function Fpay()
	if (GetCash() < 10) then
		Talk(1,"","ái chà! Ta không có tiền, không giúp được cháu rồi!")
	else
		Pay(10)
		Talk(1,"","Cám ơn ngươi! Sợi yêu đái này là ta không dùng đến, tặng ngươi!")
		SetTask(73,10)
		AddNote("Tìm được tiểu Long, đưa cho nó tiền, thuyết phục nó về nhà, nhiệm vụ hoàn thành. ")
		Msg2Player("Tìm được tiểu Long, đưa cho nó tiền, thuyết phục nó về nhà, nhiệm vụ hoàn thành. ")
		AddItem(0,6,0,1,random(0,4))
		Msg2Player("Có được 1 sợi thắt lưng bằng da. ")
		if AddRepute then AddRepute(5) end
		if AddRepute then Msg2Player("Danh vọng của bạn tăng thêm 5 điểm ") end
	end				
end

function no()
end
