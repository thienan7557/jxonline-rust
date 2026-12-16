--西北南区 凤翔府 酒楼老板对话

function main(sel)
	i = random(0,3)
	if (i == 0) then
		Talk(1,"","Phượng Tường của chúng ta là nơi rất tốt. Có bầu trời xanh thăm thẳm,hoa thơm khoe sắc, tú nam và mỹ nữ, ngoài ra còn có độ nồng của rượu và sự tinh khiết của dòng suối...")
	elseif (i == 1) then
		Talk(1,"","Tây Phụng tửu là đặc sản của Phượng Tường. Do Phượng Tường ở phía Tây bộ nên gọi là Tây Phụng tửu.")
	elseif (i == 2) then
		Talk(1,"","Loại Tây Phụng tửu này đã có lịch sử mấy trăm năm, từ đời nhà Đường đã được liệt vào loại cống phẩm dâng cho hoàng cung")
	else
		Talk(1,"","Tây Phụng tửu là loại rượu ngon nhất Phượng Tường, ra đời ở phường rượu Liễu Lâm chúng ta. Vì vậy,phường của chúng ta có thể nói là có tiếng nhất ở vùng này")
	end
end;
